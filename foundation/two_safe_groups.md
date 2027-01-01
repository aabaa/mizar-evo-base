# Compatibility of two safe groups

[TwoSafeGroups](src/two_safe_groups.miz#L87) proves both parts of the
[SG request in Formal #39](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8283376265)
as one original Base result. Supply G, H ⊆ I × J and two exclusions
Kᵢ × Lᵢ. For each exclusion, every point in either group is allowed
and every pair **within** each group has both mixed points allowed.
Allowed means that the point lies in I × J and avoids the exclusion.
The groups can overlap, and so can the exclusions.

## SG1 · All cross-group pairs

Write Rᵢ(A) when every first coordinate in A lies outside Kᵢ and
Cᵢ(A) when every second coordinate lies outside Lᵢ. For all
(a,b) in G and (x,y) in H, both (a,y) and (x,b) are allowed for
both exclusions [exactly when](src/two_safe_groups.miz#L384)

$$
\bigwedge_{i=1,2}
\left[(R_i(G)\land R_i(H))\lor(C_i(G)\land C_i(H))\right].
$$

The two choices are independent. For example, take I = J = {0,1,2},
G = {(0,0),(1,1)}, H = {(0,1),(1,0)} and exclude the singleton boxes
at (2,0) and (1,2). Only the first-coordinate direction works for
box 1 and only the second-coordinate direction works for box 2.

Fix one box and omit its index. [OneWay](src/two_safe_groups.miz#L103)
tests a first coordinate from A against a second coordinate from B.
The test passes iff R(A) or C(B). Indeed, a row hit in A forces every
column of B outside L. Conversely either restriction protects every
such mix, whose outer bounds follow from the supplied points.
[Internal](src/two_safe_groups.miz#L267) applies this with A = B to
obtain R(G) or C(G), and likewise for H. Under those two facts,
[the two cross tests](src/two_safe_groups.miz#L313) satisfy

$$
(R(G)\lor C(H))\land(R(H)\lor C(G))
\iff (R(G)\land R(H))\lor(C(G)\land C(H)).
$$

If one group is empty both of its directions hold vacuously.
The other group has a direction by internal safety. Every cross test
then passes and neither box has a violating witness.

## SG2 · A witness for the specified box

[SG2](src/two_safe_groups.miz#L343) uses the two directed witness tests
before SG1. Losing the common direction requires a row in K and a
column in L. Internal safety excludes taking both from the same group,
even from two different points of that group. Thus there are actual
(a,b) in G and (x,y) in H with

$$
(a\in K\land y\in L)\lor(x\in K\land b\in L).
$$

The [witness introduction](src/two_safe_groups.miz#L250) takes all four
coordinates in the indicated source order. The extra bounds b ∈ J and
x ∈ I in [forbidden_mix](src/two_safe_groups.miz#L65) follow from the
two original points. Reversing the groups covers the other orientation.
[Conversely](src/two_safe_groups.miz#L184), either hit rules out both
common directions for that box, regardless of the other exclusion.

For example, G = {(0,0),(0,1)} and H = {(1,2),(2,2)} are internally
safe for the singleton boxes at (0,2) and (1,0). The supplied points
(0,0) and (1,2) witness both failures in opposite orientations.
No singleton reduction, union set, maximal rectangle or general
existence result is used.

## Source and comparison record

The supplied PR heads, articles and notes matched the archived inputs
and independent audit copies. The local statement, task and stopped
source search found no equivalent result. RX1 concerns global exchange,
N7 maximal rectangles, and SB2 one additional point. All earlier
STOP, HOLD and NO-RETEST decisions remain in force.

| Prior source | Article SHA-256 | Saved archive SHA-256 |
|---|---|---|
| [#187 SB1/2](https://github.com/aabaa/mizar-evo-base/blob/ea4635d29b996af18e00b42477813156bea83120/foundation/src/two_exclusions.miz) | `2bc2c038d2eda28b798c745136f701449a0ba393533fef756aebdf97ed6122f5` | `72aaaedfc3c379bbcbfa887587dff5a2657705c9cce2d8953f191608303079c1` |
| [#177 RX2/3](https://github.com/aabaa/mizar-evo-base/blob/4a2d19819975e39db9ad2d687aee9d5ca1f97f2f/foundation/src/safe_rectangle.miz) | `9e397b1bf5719021b2f285c29ba9f7948d06a6ebbfd2c907f54dd6e0c98eedad` | `45409964ce7dfb35cadd58b0caec438412db3f2e32a4b847738f2b48d01335b0` |

Both articles are outside Base `966bd357269e7e20ad62211fa444f634ef034749`.
The local definitions preserve their point, group and direction predicates.
The proof derives the needed uniform-side condition locally. Its sole
root imports `.relations` and `.subset`. Those files, both Cargo manifests,
Cargo.lock and lib.rs are unchanged from Base.

Static preflight checked the proof grammar, witness substitutions and
71 justifications with at most six atoms each. The sole isolated
`mizar verify --locked --offline --message-format json` comparison on
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned exit 0, JSON success
and empty stderr. All seven inputs and the native tools retained their
hashes. The article SHA-256 is
`1158a3f0bdad7bf01858c3005fe4443993095625727f3e0ebe6f4c62550c33f1`.
Independent audit and formal admission remain pending.

## Separate finite supplement

On three coordinate values, the supplement checked 85,568,131 ordered
cases meeting the premises, including 2,253,490 with an empty group.
It computed the mixed points directly, testing all ordered pairs of
boxes in parallel and counting outer bounds by multiplicity. Of these
cases 83,302,291 were compatible. The finite calculation is separate
from the comparison.
