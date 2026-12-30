# B40 · Commuting with a partial identity

[PartialIdentityCommutation](src/partial_identity_commutation.miz#L34-L50)
is an original Base comparison for
[Formal #39](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8221760225).
Its single isolated comparison passed. Admission remains open.

Let R ⊆ A × A and U ⊆ A. Write Δ(U) for the identity restricted to U.
The theorem uses the first two outputs of
[#110 at 6875233](https://github.com/aabaa/mizar-evo-base/blob/6875233d3e5585f2457a64fe8a8a13b20bec2813/foundation/src/partial_identity.miz#L106-L116)
with B = A and V = U. Both diagonal witnesses have exactly the loops
on U by their all-object laws. Both composite witnesses lie inside R.

| Path in traversal order | Set compared in B40 | Test on an edge (x,y) of R |
| --- | --- | --- |
| Δ(U) then R | R ∩ (U × A) | x ∈ U |
| R then Δ(U) | R ∩ (A × U) | y ∈ U |

**The two sets are equal iff every edge of R has both endpoints in U
or both outside U.** This includes empty relations, unused vertices
and rows with multiple outputs. For example, if the only edge is
(a,b) with a ≠ b, the cut {b} is forward invariant but fails the
test. The first composite is empty and the second contains (a,b).

## Argument and witnesses

* [Necessity](src/partial_identity_commutation.miz#L158-L204) uses
  the square bound to discharge the unused coordinate of each test.
  Equality transfers membership between the two intersections.
* [Sufficiency](src/partial_identity_commutation.miz#L206-L273) takes
  any p ∈ R. The bound gives a,b ∈ A with p = (a,b). Agreement gives
  the same answer to both rectangle tests for this p. Outside R both
  intersections exclude p. Extensionality now gives equality.
* [Agreement passes to both cuts](src/partial_identity_commutation.miz#L81-L132)
  by applying conjunction and negation to the two membership tests
  on the same edge. Since both endpoints belong to A, one commuting U
  suffices for [C = A ∖ U](src/partial_identity_commutation.miz#L275-L334).
  Given commuting U and V, take [M = U ∩ V and D = U ∖ V](src/partial_identity_commutation.miz#L336-L404).
  Each difference separates inside its first argument. All three
  witnesses are bounded by A before applying the criterion again.

## Scope and evidence

The prior screen covered 281 saved comparisons in 38 series, including
169 nonzero outcomes. No equivalent target or known shared failing step
was found. MembershipEquivalence (9159ed5) constructs a maximal relation
for a fixed membership test. SaturatedSubsetClosure (5f368a0) treats
fibers of a surjection. Here the relation is arbitrary and fixed.
The stopped full-unit and B27 converse-composite goals remain closed.

The module imports only the parent definitions in `.relations` and
`.subset`. It uses #110's exact restrictions directly, reuses its local
pair tests and uses the bounded difference from 5f368a0. The comparison
checks equality of these explicit sets. The link to composition comes
from #110's separate comparison. No family of commuting subsets is formed.

| Record | Value |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement SHA-256 | `1a57a4622081340f1232d5d394ecca2068edd4b6c0ef168aac91cc287bc8b9f4` |
| Module SHA-256 | `4ecd7bcde51d90c2053cf62c2e9048f1378a2457267107b3d43f7e614127c2cb` |

Run 001 used the unchanged six-atom limit. Locked, offline metadata
and verification each exited 0 with empty stderr. Read-only review
matched the statement, the seven inputs before and after, the single
success record and the earlier records. Separate finite checks on
carriers of sizes 0 through 3 covered 531 relations, 4,165 cuts and
3,513 ordered pairs of commuting cuts. No replay, retry, combined
verification, pin change, admission, coverage claim or merge.
