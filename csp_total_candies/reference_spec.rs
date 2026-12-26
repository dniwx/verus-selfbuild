use vstd::prelude::*;

fn main() {}

verus! {

pub fn total_candies(n: i32) -> (result: i32)
    requires
        1 <= n <= 100,
    ensures
        result as int == (n as int) * (n as int + 1) / 2,
{
}

}
