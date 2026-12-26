use vstd::prelude::*;

fn main() {}

verus! {

pub fn solve(a: char, b: char) -> (result: char)
    requires
        a == 'H' || a == 'D',
        b == 'H' || b == 'D',
    ensures
        result == if a == b { 'H' } else { 'D' },
{
    if a == b { 'H' } else { 'D' }
}

}
