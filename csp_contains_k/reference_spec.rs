use vstd::prelude::*;

fn main() {}

verus! {

pub fn contains_k(arr: Vec<i32>, k: i32) -> (result: bool)
    requires
        arr.len() <= 1000,
        forall|i: int| 0 <= i < arr@.len() ==> -1000 <= #[trigger] arr@[i] <= 1000,
        -1000 <= k <= 1000,
    ensures
        result <==> (exists|i: int| 0 <= i < arr@.len() && arr@[i] == k),
{
}

}
