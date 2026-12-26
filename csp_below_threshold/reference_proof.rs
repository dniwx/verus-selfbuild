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
    let mut i: usize = 0;
    while i < l.len()
        invariant
            0 <= i <= l.len(),
            forall|j: int| 0 <= j < i ==> l@[j] < t,
        decreases l.len() - i,
    {
        if l[i] >= t {
            assert(l@[i as int] >= t);
            return false;
        }
        i += 1;
    }
    assert(forall|j: int| 0 <= j < l@.len() ==> l@[j] < t);
    true
}

}
