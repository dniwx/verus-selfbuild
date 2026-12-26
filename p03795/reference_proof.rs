use vstd::prelude::*;

fn main() {}

verus! {

pub fn solve(n: i64) -> (result: i64)
    requires
        1 <= n <= 100,
    ensures
        result as int == 800 * (n as int) - 200 * ((n as int) / 15),
{
    assert(n * 800 <= 80000) by (nonlinear_arith)
        requires 1 <= n <= 100;
    assert((n / 15) * 200 <= 1400) by (nonlinear_arith)
        requires 1 <= n <= 100;
    800 * n - 200 * (n / 15)
}

}
