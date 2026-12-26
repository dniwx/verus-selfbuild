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
}

}
