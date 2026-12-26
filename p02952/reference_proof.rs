use vstd::prelude::*;

fn main() {}

verus! {

pub fn solve(n: i64) -> (result: i64)
    requires
        1 <= n <= 100_000,
    ensures
        result as int == if n < 10 {
            n as int
        } else if n < 100 {
            9int
        } else if n < 1000 {
            9int + n as int - 100 + 1
        } else if n < 10000 {
            909int
        } else if n < 100000 {
            909int + n as int - 10000 + 1
        } else {
            90909int
        },
{
    if n < 10 {
        n
    } else if n < 100 {
        9
    } else if n < 1000 {
        9 + n - 100 + 1
    } else if n < 10000 {
        909
    } else if n < 100000 {
        909 + n - 10000 + 1
    } else {
        90909
    }
}

}
