use vstd::prelude::*;

fn main() {}

verus! {

pub fn solve(a: u32, b: u32, c: u32) -> (result: usize)
    requires
        1 <= a <= 100,
        1 <= b <= 100,
        1 <= c <= 100,
    ensures
        result as int == if a == b && b == c {
            1int
        } else if a == b || a == c || b == c {
            2int
        } else {
            3int
        },
{
    if a == b && b == c {
        1
    } else if a == b || a == c || b == c {
        2
    } else {
        3
    }
}

}
