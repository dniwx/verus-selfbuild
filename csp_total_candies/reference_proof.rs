use vstd::prelude::*;

fn main() {}

verus! {

pub fn total_candies(n: i32) -> (result: i32)
    requires
        1 <= n <= 100,
    ensures
        result as int == (n as int) * (n as int + 1) / 2,
{
    let mut total: i32 = 0;
    let mut i: i32 = 1;
    while i <= n
        invariant
            1 <= i <= n + 1,
            n <= 100,
            0 <= total <= 5050,
            total as int == (i as int - 1) * (i as int) / 2,
        decreases
            n - i + 1,
    {
        let ghost old_total: int = total as int;
        let ghost old_i: int = i as int;
        assert(old_total + old_i <= 5050) by (nonlinear_arith)
            requires
                1 <= old_i <= n,
                old_total == (old_i - 1) * old_i / 2,
                n <= 100;
        total = total + i;
        i = i + 1;
        assert(total as int == (i as int - 1) * (i as int) / 2) by (nonlinear_arith)
            requires
                1 <= old_i <= n,
                old_total == (old_i - 1) * old_i / 2,
                total as int == old_total + old_i,
                i as int == old_i + 1,
                n <= 100;
    }
    total
}

}
