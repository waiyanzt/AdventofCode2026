mod pt1;
mod pt2;

use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let contents = common::read_input(env!("CARGO_MANIFEST_DIR"), "input.txt")?;

    println!("Part 1: {}", pt1::solve(&contents));
    println!("Part 2: {}", pt2::solve(&contents));
    Ok(())
}
