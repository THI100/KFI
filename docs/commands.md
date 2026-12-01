Commands
===

1. Init:
  - What init does: Creates a new vault based on the arguments that had been implemented.
  - Which arguments does it takes: 2 obrigatory fields name and path it can be absolute or relative.
  - What it makes: Does a .vault dir and a .vaultbypass file (the file is possible to be added). The .vault has all tracks of the contents and much more, the rest will be detailed below.
  - Structure for the generated contents:
    - .vault:
    ```
    .vault/
    │
    ├── REFER
    ├── config.toml
    ├── index.db
    │
    ├── branches/
    │   ├── trunk/
    │   │   ├── HEAD
    │   │   ├── saves/
    │   │   └── refs/
    │   │
    │   └── example/
    │       ├── HEAD
    │       ├── saves/
    │       └── refs/
    │
    ├── objects/
    │   ├── blobs/
    │   ├── trees/
    │   ├── manifests/
    │   └── metadata/
    │
    ├── info/
    │   ├── vault.json
    │   ├── statistics.json
    │   └── sessions/
    │
    └── temp/
        └── unaudited_saves/
    ```
    - .vaultbypass: utilize ```file_name``` for files, ```dir/``` for folders, for general file types utilize ```*.txt``` for them to be excluded from the vault tracking system, .vault/ is already defined to be bypassed on the system itself.

2. Open:
  - What open does: Open a different vault at a command
  - Which arguments does it takes: 1 obrigatory argument, the vault name.
  - Dependency: a external file that is currently named store.toml for more information refer to commands_templates.

3. Add:
  - What does: Adds untracked files into the snapshot system, and prepare them and their metadata to be saved.
  - Which Arguments does it takes: obrigatory boolean of all files and a optional files destinations.
  - Detailed walk through:
    1. It needs to verify the path (see if the file is existent), in case the all bool is allowed, check all the folder content. X
    2. Check the ignored paths on .vaultbypass, and remove those from the path vector, note: The files tha were inserted optionally will ignore this part. X
    3. Create snapshots of all the files based on their paths. X
    4. Hash (at 128 bits) the snapshot content to generate an blob name and store them into .vault/objects/blobs. X
    5. Create an pseudo-save name based on the enviroment folder names, and a tree/folder sturcture copying the enviroment itself. X
    6. Add the blob references into the pseudo-save. X
    7. Save the pseudo-save in ./vault/temp/unaudited_saves. X
    8. Sled integration for loop 1. X
    9. Output the message of success or error. X

4. Remove:
  - What does: Removes files from the snapshot system.
  - Which arguments: files, a list of paths.
  - Walk through:
    1. It needs to verify the path (see if the file is existent)
    2. Hash (at 128 bits) the snapshot content to generate an blob name
    3. Delete the hash/blob in the pseudo-save and tree structure file in ./.vault/temp/unaudited_saves.
    4. Delete the hash/blob from the db.
    5. Delete the snapshot referent to the hash/blob.
    6. Output the message of success or error.

5. Save:
  - What does: This saves /unaudited_saves/tmp into a custom blockchain included in .vault/
  - Which arguments: message (string in ""), flags (marked by - or --).
  - Walk through:
    1.
    2.
