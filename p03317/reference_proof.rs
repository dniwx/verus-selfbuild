use vstd::prelude::*;

fn main() {}

verus! {

pub open spec fn answer(n: int, k: int) -> int
    recommends
        k >= 2,
{
    (n + k - 3) / (k - 1)
}

pub fn solve(n: usize, k: usize, a: Vec<usize>) -> (result: usize)
    requires
        2 <= k <= n <= 100_000,
        a.len() == n,
    ensures
        result as int == answer(n as int, k as int),
{
    let r = (n + k - 3) / (k - 1);
    r
}

}
