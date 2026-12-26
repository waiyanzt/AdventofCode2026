use std::fs;
use std::io;
use std::path::Path;
use std::str::FromStr;

/// Reads a UTF-8 file at any path into a `String`.
pub fn read_file(path: impl AsRef<Path>) -> io::Result<String> {
    fs::read_to_string(path)
}

/// Reads an input file located inside a crate's directory (`env!("CARGO_MANIFEST_DIR")`).
///
/// Works consistently whether you run `cargo run -p day01` from the workspace root
/// or `cargo run` from inside `day01/`.
pub fn read_input(manifest_dir: &str, filename: &str) -> io::Result<String> {
    let path = Path::new(manifest_dir).join(filename);
    read_file(path)
}

/// Parses each non-empty trimmed line of `input` into a `Vec<T>`.
pub fn parse_lines<T>(input: &str) -> Result<Vec<T>, T::Err>
where
    T: FromStr,
{
    input
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::parse::<T>)
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_non_empty_lines() {
        let raw = " 10 \n\n -5\r\n42\n";
        let nums: Vec<i32> = parse_lines(raw).unwrap();
        assert_eq!(nums, vec![10, -5, 42]);
    }

    #[test]
    fn returns_err_on_invalid_number() {
        let raw = "10\nnot_a_number\n";
        let result: Result<Vec<i32>, _> = parse_lines(raw);
        assert!(result.is_err());
    }
}
