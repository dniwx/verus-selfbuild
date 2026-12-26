use vstd::prelude::*;

fn main() {}

verus! {

pub fn below_threshold(l: Vec<i32>, t: i32) -> (result: bool)
    requires
        l.len() <= 1000,
        forall|i: int| 0 <= i < l@.len() ==> -1000 <= #[trigger] l@[i] <= 1000,
        -1000 <= t <= 1000,
    ensures
        result <==> (forall|i: int| 0 <= i < l@.len() ==> l@[i] < t),
{
}

}
