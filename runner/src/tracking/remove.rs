use cli::models;
use helper::read_store;
use rayon::prelude::*;
use std::collections::{HashMap, HashSet};
use std::error::Error;
use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::mpsc;

type Errors = Box<dyn Error>;

struct Removal {
    source_file: PathBuf,
    hash: String,
    snapshot_path: PathBuf,
    db_value: Vec<u8>,
}

pub fn run(args: models::RemArgs) -> Result<(), Errors> {
    let alive = fs::canonicalize(read_store()?)?;
    let saves_dir = alive.join(".vault/temp/unaudited_saves/tmp");
    let blobs_dir = alive.join(".vault/objects/blobs");
    if !saves_dir.is_dir() {
        return Err("The unaudited saves directory does not exist!".into());
    }
    if !blobs_dir.is_dir() {
        return Err("The blob directory does not exist!".into());
    }

    let db = sled::open(alive.join(".vault/index"))?;
    let (sender, receiver) = mpsc::channel::<Result<Removal, String>>();
    let producer = sender.clone();
    drop(sender);

    // Loop 1 finds each staged snapshot in parallel and sends its index data.
    // Loop 2 collects the results while rayon workers are still running.
    let (find_result, removals) = rayon::join(
        || -> Result<(), String> {
            let db = db.clone();
            let result = args.files.par_iter().try_for_each(|file| {
                let result = (|| {
                    let origin = if file.is_absolute() {
                        file.clone()
                    } else {
                        alive.join(file)
                    };
                    let origin = fs::canonicalize(origin).map_err(|error| error.to_string())?;
                    if !origin.is_file() {
                        return Err(format!("file does not exist: {}", origin.display()));
                    }
                    let relative = origin.strip_prefix(&alive).map_err(|_| {
                        format!("file is outside the active vault: {}", origin.display())
                    })?;
                    let source_file = saves_dir
                        .join(relative.parent().unwrap_or(Path::new("")))
                        .join("source");
                    if !source_file.is_file() {
                        return Err(format!("file is not staged: {}", origin.display()));
                    }

                    let target_name = origin
                        .file_name()
                        .ok_or_else(|| format!("file path has no name: {}", origin.display()))?;
                    let source = File::open(&source_file).map_err(|error| error.to_string())?;
                    for line in BufReader::new(source).lines() {
                        let line = line.map_err(|error| error.to_string())?;
                        let hash = line.trim().trim_end_matches(',');
                        if hash.is_empty() {
                            continue;
                        }
                        let Some(value) =
                            db.get(hash.as_bytes()).map_err(|error| error.to_string())?
                        else {
                            continue;
                        };
                        let stored_path = PathBuf::from(String::from_utf8_lossy(&value).as_ref());
                        let snapshot_path = stored_path;
                        if !snapshot_path.is_file() {
                            continue;
                        }
                        let mut snapshot = BufReader::new(
                            File::open(&snapshot_path).map_err(|error| error.to_string())?,
                        );
                        let mut header = String::new();
                        snapshot
                            .read_line(&mut header)
                            .map_err(|error| error.to_string())?;
                        if header.trim_end_matches(['\r', '\n']) == target_name.to_string_lossy() {
                            return Ok(Removal {
                                source_file: source_file.clone(),
                                hash: hash.to_owned(),
                                snapshot_path,
                                db_value: value.to_vec(),
                            });
                        }
                    }
                    Err(format!("file is not staged: {}", origin.display()))
                })();
                producer.send(result).map_err(|error| error.to_string())?;
                Ok(())
            });
            drop(producer);
            result
        },
        || receiver.into_iter().collect::<Result<Vec<_>, _>>(),
    );

    find_result.map_err(|error| -> Errors { error.into() })?;
    let mut removals = removals.map_err(|error| -> Errors { error.into() })?;
    let mut unique = HashSet::new();
    removals.retain(|item| unique.insert(item.hash.clone()));
    if removals.is_empty() {
        return Err("No staged files were found to remove.".into());
    }

    // Keep originals and move blobs to temporary names until all index and
    // source-file updates succeed. This lets failures restore the staged state.
    let mut source_originals = HashMap::<PathBuf, Vec<u8>>::new();
    for item in &removals {
        if !source_originals.contains_key(&item.source_file) {
            source_originals.insert(item.source_file.clone(), fs::read(&item.source_file)?);
        }
    }
    let mut source_updates = source_originals
        .iter()
        .map(|(path, bytes)| (path.clone(), bytes.clone()))
        .collect::<HashMap<_, _>>();
    for item in &removals {
        let bytes = source_updates
            .get_mut(&item.source_file)
            .expect("source captured");
        let old = String::from_utf8_lossy(bytes);
        let filtered = old
            .lines()
            .filter(|line| line.trim().trim_end_matches(',') != item.hash)
            .collect::<Vec<_>>()
            .join("\n");
        *bytes = if filtered.is_empty() {
            Vec::new()
        } else {
            format!("{filtered}\n").into_bytes()
        };
    }

    let mut removed_keys = Vec::<(Vec<u8>, Vec<u8>)>::new();
    let mut quarantined = Vec::<(PathBuf, PathBuf)>::new();
    let operation = (|| -> Result<(), String> {
        for item in &removals {
            let key = item.hash.as_bytes().to_vec();
            db.remove(&key).map_err(|error| error.to_string())?;
            removed_keys.push((key, item.db_value.clone()));
            let quarantine = blobs_dir.join(format!("remove_{}.tmp", item.hash));
            if quarantine.exists() {
                return Err(format!(
                    "temporary removal file already exists: {}",
                    quarantine.display()
                ));
            }
            fs::rename(&item.snapshot_path, &quarantine).map_err(|error| error.to_string())?;
            quarantined.push((quarantine, item.snapshot_path.clone()));
        }
        db.flush().map_err(|error| error.to_string())?;
        for (path, bytes) in &source_updates {
            fs::write(path, bytes).map_err(|error| error.to_string())?;
        }
        Ok(())
    })();

    if let Err(error) = operation {
        for (path, bytes) in &source_originals {
            let _ = fs::write(path, bytes);
        }
        for (quarantine, original) in quarantined.iter().rev() {
            let _ = fs::rename(quarantine, original);
        }
        for (key, value) in &removed_keys {
            let _ = db.insert(key.as_slice(), value.as_slice());
        }
        let _ = db.flush();
        return Err(error.into());
    }

    for (quarantine, _) in quarantined {
        fs::remove_file(quarantine)?;
    }

    let paths = args
        .files
        .iter()
        .map(|path| path.display().to_string())
        .collect::<Vec<_>>()
        .join(", ");
    println!("successfully removed the following files from the active vault: {paths}");
    Ok(())
}
