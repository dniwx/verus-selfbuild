use vstd::prelude::*;

fn main() {}

verus! {

pub fn resolve(n: i64, k: i64) -> (result: i64)
    requires
        1 <= n <= 100,
        1 <= k <= 100,
    ensures
        result as int == if n % k == 0 { 0int } else { 1int },
{
    if n % k == 0 { 0 } else { 1 }
}

}
