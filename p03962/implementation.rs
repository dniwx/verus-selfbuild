pub fn solve(a: u32, b: u32, c: u32) -> usize {
    if a == b && b == c {
        1
    } else if a == b || b == c {
        2
    } else {
        3
    }
}
