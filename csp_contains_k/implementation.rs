pub fn contains_k(arr: Vec<i32>, k: i32) -> bool {
    let mut i = 0;
    while i + 1 < arr.len() {
        if arr[i] == k {
            return true;
        }
        i += 1;
    }
    false
}
