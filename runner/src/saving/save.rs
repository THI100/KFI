use cli::models;
use std::error::Error;

type Errors = Box<dyn Error>;

struct SaveBlock {
    save_id: String,
    parent_save: Option<String>,

    root_hash: String,

    timestamp: u64,

    previous_block_hash: String,
    block_hash: String,

    signature: Vec<u8>,
}

pub fn run(args: models::SaveArgs) -> Result<(), Errors> {
    return Err(format!(
        "Work in progress, but this is the command and arguments: Save: {args:#?}"
    )
    .into());
}
