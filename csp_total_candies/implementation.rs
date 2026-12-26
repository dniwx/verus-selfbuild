pub fn total_candies(n: i32) -> i32 {
    let mut total = 0;
    let mut i = 1;
    while i < n {
        total += i;
        i += 1;
    }
    total
}
