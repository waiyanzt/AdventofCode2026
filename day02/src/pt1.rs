#[derive(Debug, Clone, Copy)]
// waypoint enum variants (note: rust numbers them 0,1,2,etc under the hood in the order they were declared in)
enum Waypoints {
    R,
    O,
    Y,
    G,
    B,
    V,
}

pub fn solve(contents: &str) -> usize {
    let program = contents.trim();
    let mut current = Waypoints::R;
    let mut total_distance: usize = 0;

    // go through the program variable which holds all the char waypoints to traverse,
    // and shift current to target after each step
    // and count the total distance travelled
    for c in program.chars() {
        let target = match c {
            'r' => Waypoints::R,
            'o' => Waypoints::O,
            'y' => Waypoints::Y,
            'g' => Waypoints::G,
            'b' => Waypoints::B,
            'v' => Waypoints::V,
            _ => panic!("Invalid waypoint!:{}", c),
        };
        // casting target and current both once right before the if comparison
        let cur = current as usize;
        let tgt = target as usize;
        if tgt > cur {
            // direct forward move within the same roygbv cycle (e.g. orange(1) -> violet(5))
            total_distance += tgt - cur;
        } else {
            // wrap-around past the end of roygbv, or full lap on same color (e.g. violet(5) -> orange(1), or red(0) -> red(0))
            total_distance += 6 - cur + tgt;
        }
        current = target;
    }

    total_distance
}
