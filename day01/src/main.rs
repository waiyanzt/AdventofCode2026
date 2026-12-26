use std::error::Error;

fn main() -> Result<(), Box<dyn Error>> {
    let contents = common::read_input(env!("CARGO_MANIFEST_DIR"), "input.txt")?;
    let nums: Vec<i32> = common::parse_lines(&contents)?;

    let solution = solve(nums);
    println!("{solution}");
    Ok(())
}

fn solve(mut v: Vec<i32>) -> i64 {
    v.sort_unstable();
    let mut top3 = [(usize::MAX, 0i32); 3];
    for chunk in v.chunk_by(|a, b| a == b) {
        let count = chunk.len();
        let num = chunk[0];
        if count < top3[2].0 {
            top3[2] = (count, num);
            top3.sort_unstable();
        }
    }

    top3.iter().map(|t| t.1 as i64).product()
}
