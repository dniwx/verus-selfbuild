pub fn below_threshold(l: Vec<i32>, t: i32) -> bool {
    for &x in &l {
        if x > t {
            return false;
        }
    }
    true
}
