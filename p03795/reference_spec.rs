use vstd::prelude::*;

fn main() {}

verus! {

pub fn solve(n: i64) -> (result: i64)
    requires
        1 <= n <= 100,
    ensures
        result as int == 800 * (n as int) - 200 * ((n as int) / 15),
{
}

}
