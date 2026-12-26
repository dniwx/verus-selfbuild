# Maximum value minus cost from a subset of gems

There are `N` gems. Gem `i` has value `V_i` and costs `C_i`.
You may choose any subset of the gems, including the empty subset.

Let `X` be the sum of values of the chosen gems and `Y` the sum of their costs.
Return the maximum possible value of `X - Y`.

## Constraints

- `1 <= N <= 20`
- `1 <= V_i <= 50`
- `1 <= C_i <= 50`
- `V` and `C` each have length `N`

## Input

`N`
`V_1 ... V_N`
`C_1 ... C_N`

## Output

The maximum possible `X - Y` over all subsets.

## Examples

- `N=3`, `V=[10,2,5]`, `C=[6,3,4]` → `5` (choose gems 1 and 3)
- `N=4`, `V=[13,21,6,19]`, `C=[11,30,6,15]` → `6`
- `N=1`, `V=[1]`, `C=[50]` → `0` (choose nothing)
