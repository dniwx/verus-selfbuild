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
    let mut i: usize = 0;
    while i < arr.len()
        invariant
            0 <= i <= arr.len(),
            forall|j: int| 0 <= j < i ==> arr@[j] != k,
        decreases arr.len() - i,
    {
        if arr[i] == k {
            assert(arr@[i as int] == k);
            return true;
        }
        i += 1;
    }
    assert(forall|j: int| 0 <= j < arr@.len() ==> arr@[j] != k);
    false
}

}
