use vstd::prelude::*;

fn main() {}

verus! {

pub fn solve(a: i64, b: i64) -> (result: i64)
    requires
        0 <= a <= 23,
        0 <= b <= 23,
    ensures
        result == (a + b) % 24,
{
    (a + b) % 24
}

}
