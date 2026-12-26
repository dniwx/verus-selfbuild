# Minimum operations to equalize a permutation

There is a sequence `A` of length `N` that is a permutation of `1..N`.
One operation chooses `K` consecutive elements and replaces each of them with the minimum
of those `K` elements. The goal is to make all elements equal; the target value is always
achievable under the constraints.

Return the minimum number of operations.

## Constraints

- `2 <= K <= N <= 100000`
- `A` is a permutation of `1..N`
- `A` has length `N`

## Input

`N K`
`A_1 A_2 ... A_N`

## Output

A single integer: the minimum number of operations.

## Examples

- `N=4, K=3, A=[2,3,1,4]` → `2`
- `N=3, K=3, A=[1,2,3]` → `1`
- `N=8, K=3, A=[7,3,1,8,4,6,2,5]` → `4`
- Boundary: `N=5, K=4, A=[1,2,3,4,5]` → `2`

The implementation must return the minimum number, not the number of elements.
