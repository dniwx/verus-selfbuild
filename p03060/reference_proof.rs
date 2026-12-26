use vstd::prelude::*;

fn main() {}

verus! {

pub open spec fn best_gain(vs: Seq<u32>, cs: Seq<u32>, i: int) -> int
    recommends
        0 <= i <= vs.len(),
        vs.len() == cs.len(),
    decreases i,
{
    if i <= 0 {
        0int
    } else {
        let prev = best_gain(vs, cs, i - 1);
        let d = vs[i - 1] as int - cs[i - 1] as int;
        prev + if d > 0 { d } else { 0 }
    }
}

pub fn solve(n: u32, vs: Vec<u32>, cs: Vec<u32>) -> (result: i32)
    requires
        1 <= n <= 20,
        vs.len() == n as usize,
        cs.len() == n as usize,
        forall|i: int| 0 <= i < vs@.len() ==> 1 <= #[trigger] vs@[i] as int <= 50,
        forall|i: int| 0 <= i < cs@.len() ==> 1 <= #[trigger] cs@[i] as int <= 50,
    ensures
        result as int == best_gain(vs@, cs@, n as int),
{
    let mut result: i32 = 0;
    let mut i: usize = 0;
    while i < n as usize
        invariant
            0 <= i <= n as usize,
            i as int <= n as int,
            n <= 20,
            vs.len() == n as usize,
            cs.len() == n as usize,
            forall|j: int| 0 <= j < vs@.len() ==> 1 <= #[trigger] vs@[j] as int <= 50,
            forall|j: int| 0 <= j < cs@.len() ==> 1 <= #[trigger] cs@[j] as int <= 50,
            result as int == best_gain(vs@, cs@, i as int),
            result as int <= (i as int) * 49,
        decreases n as usize - i,
    {
        assert(i < vs.len());
        assert(i < cs.len());
        assert(1 <= vs@[i as int] as int <= 50);
        assert(1 <= cs@[i as int] as int <= 50);
        let d: i32 = vs[i] as i32 - cs[i] as i32;
        if d > 0 {
            assert(d <= 49);
            assert(result as int + d as int <= (i as int + 1) * 49);
            assert(i as int <= 20);
            assert(result as int + d as int <= 1029);
            result = result + d;
        }
        i = i + 1;
    }
    result
}

}
