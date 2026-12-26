pub fn solve(n: i64) -> i64 {
    if n < 10 {
        n
    } else if n < 100 {
        9
    } else if n < 1000 {
        9 + n - 100 + 1
    } else if n < 10000 {
        909
    } else if n < 100000 {
        909 + n - 10000 + 1
    } else {
        90909
    }
}
