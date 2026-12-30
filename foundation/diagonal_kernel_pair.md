# The diagonal of the equality pair of a map

[DiagonalKernelPair](src/diagonal_kernel_pair.miz#L144-L170) constructs
four sets from a total graph F of a map f from A to B. The graph lies
in A × B, has an output for every element of A and is single-valued.
These are all the hypotheses.

| Set | Description |
| --- | --- |
| P | The pairs (a,b) in A × A with f(a) = f(b) |
| L, R | The graphs of the first and second projections from P to A |
| D | The graph of the diagonal map δ from A to P sending x to (x,x) |

The [bounded cuts](src/diagonal_kernel_pair.miz#L83-L112) use the
equality-pair construction of [Base #108](https://github.com/aabaa/mizar-evo-base/pull/108)
with both maps equal to F. The membership test compares whole output
rows. Totality makes each row inhabited and functionality makes it a
singleton. The [projection proof](src/diagonal_kernel_pair.miz#L304-L588)
uses P ⊆ A × A to decode every point, so the coordinate formulas
determine both graphs on their entire domain.

Every row agrees with itself. Thus (x,x) lies in P for every x in A.
[Separating inside A × P](src/diagonal_kernel_pair.miz#L727-L831)
gives exactly the edges (x,(x,x)). Both projections reverse every such
edge, so [both composites](src/diagonal_kernel_pair.miz#L1241-L1300)
L ∘ δ and R ∘ δ are the identity on A. The formulas test arbitrary
endpoints and exclude paths starting outside A.

## Three equivalent conditions

1. [If f is injective, δ is onto P.](src/diagonal_kernel_pair.miz#L913-L1033)
   For (a,b) in P, take an output of F at a. It is also an output at b.
   Injectivity gives a = b, so a maps to the given pair.
2. [If δ is onto P, L = R.](src/diagonal_kernel_pair.miz#L1036-L1138)
   For each p in P a preimage x gives the edge (p,x) in both graphs.
   Single-valuedness puts every edge of L in R. Since both graphs are
   total on P, inclusion gives equality by
   [extensionality](src/diagonal_kernel_pair.miz#L591-L677).
3. [If L = R, f is injective.](src/diagonal_kernel_pair.miz#L1142-L1238)
   If F relates a and b to the same value, its bound puts both in A
   and single-valuedness makes the two rows equal. At (a,b) in P the
   same projection graph therefore has outputs a and b, forcing a = b.

For empty A all four sets are empty and all three conditions hold.
No surjectivity of f, choice of representatives or quotient is required.

## Comparison evidence

This original Base Draft imports only the public relations and subset
modules. It includes the relevant local proof steps from #108
(`5cea760`) and B19 (`086c608`), including the return law from
`291f3eb`. The [witnesses](src/diagonal_kernel_pair.miz#L1337-L1391)
are constructed in this proof. No earlier comparison theorem is assumed.

Run 001 used the six unchanged shared files of Base
`966bd357269e7e20ad62211fa444f634ef034749` and this module. Locked,
offline metadata and verification both exited 0 with empty stderr.
The saved comparator was `b909a5faba5cb31877c17e0d6f6359db3972eb55`,
SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
The six-atom limit was unchanged. Separate finite checks covered all
5,705 maps on one pair of carriers for each size combination from 0 to 5.

Isolated comparison only. No replay, full run, ordinary admission,
independent certification, MML credit, build or pin change.
