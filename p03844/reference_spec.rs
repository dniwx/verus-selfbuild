use vstd::prelude::*;

fn main() {}

verus! {

pub fn solve(a: i32, b: i32, op: char) -> (result: i32)
    requires
        1 <= a <= 1_000_000_000,
        1 <= b <= 1_000_000_000,
        op == '+' || op == '-',
    ensures
        op == '+' ==> result as int == a as int + b as int,
        op == '-' ==> result as int == a as int - b as int,
{
}

}
