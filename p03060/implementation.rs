pub fn solve(n: u32, vs: Vec<u32>, cs: Vec<u32>) -> i32 {
    let mut result: i32 = 0;
    let mut i: usize = 0;
    while i < n as usize {
        let d: i32 = vs[i] as i32 - cs[i] as i32;
        if d > 0 {
            result = result + d;
        }
        i += 1;
    }
    result
}
