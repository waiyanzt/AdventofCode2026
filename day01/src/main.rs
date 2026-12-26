use std::fs;

fn main() {
    let contents: String = fs::read_to_string("input.txt").unwrap();
    let mut v: Vec<i32> = contents
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.trim().parse::<i32>().unwrap())
        .collect();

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

    let solution: i64 = top3.iter().map(|t| t.1 as i64).product();
    println!("{}", solution);
}
