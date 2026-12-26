use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let _contents = common::read_input(env!("CARGO_MANIFEST_DIR"), "input.txt")?;
    Ok(())
}
