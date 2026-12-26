pub fn solve(a: i32, b: i32, op: char) -> i32 {
    match op {
        '+' => a + b,
        '-' => a - b,
        _ => panic!("unsupported operator"),
    }
}
