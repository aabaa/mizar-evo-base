# B44 · Endpoint agreement and rectangular restriction

[RectangleRestrictionAgreement](src/rectangle_restriction_agreement.miz#L80-L103)
is an original Base draft for [Formal #39, B44](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8236430648).
Its first and only isolated comparison passed. Independent review is pending.

Let R ⊆ A × A and U ⊆ A. Say R respects U if every edge (x,y) of R
satisfies x ∈ U ⇔ y ∈ U. **R respects U exactly when its two square
restrictions together recover R.** The converse relation also respects U
whenever R does. If S ⊆ A × A respects the same U, and R respects U,
then R ∪ S and S ∘ R both respect U.

## What the restrictions retain

The [first four witnesses](src/rectangle_restriction_agreement.miz#L229-L372)
exist for every typed R and U, before any agreement assumption.

    C = A ∖ U
    X = R ∩ (U × U)
    Y = R ∩ (C × C)
    W = X ∪ Y ⊆ R

For an edge (x,y) of R the bound places both endpoints in A. The two
squares test whether both endpoints belong to U or both lie outside U.
Thus W retains exactly the edges with matching membership. To prove
W = R under agreement, the proof takes an arbitrary p ∈ R and uses
the product bound to obtain a,b ∈ A with p = (a,b). This proves
membership in W for every p ∈ R and justifies equality of the sets.

For example, let A = {a,b}, a ≠ b, U = {a} and R = {(a,a),(b,a),(b,b)}.
Every edge starting in U ends in U, yet (b,a) is lost. The two loops
survive. A crossing in the other direction is lost as well. With U empty
or U = A one square alone recovers R.

## Three more bounded witnesses

* [I](src/rectangle_restriction_agreement.miz#L375-L428) selects the
  reversals of R in A × A. Reversing the two membership tests preserves
  their equivalence.
* [J and H](src/rectangle_restriction_agreement.miz#L430-L546) separate
  the union and the composite inside A × A. The union law holds for
  arbitrary objects. For H the path follows R first, then S. The same
  middle point y gives x ∈ U ⇔ y ∈ U ⇔ z ∈ U.

All seven witnesses are explicit. Empty carriers, isolated vertices and
multiple outputs per row are allowed. Neither relation needs to be a map.

## Prior results and comparison scope

The screen matched all 285 entries in the saved B42 inventory and added
B42 itself, giving 286 attempts in 43 series, including 169 nonzero exits.
It also covered 297 historical Foundation source and note revisions and
124 additional local sources or fragments. No equivalent result or STOP
was found. The stopped B22 sum and B27 diagonal tests remain closed.

The proof uses local arguments from [#110](https://github.com/aabaa/mizar-evo-base/pull/110)
for endpoint bounds, [#114](https://github.com/aabaa/mizar-evo-base/pull/114)
for bounded composition and [#116](https://github.com/aabaa/mizar-evo-base/pull/116)
for the agreement test and complement. B40 varies the subset for a fixed
relation. Here the same subset is tested across relations. The reverse
filter follows BoundedInverse (`7ac2f1e`). Only `.relations` and `.subset`
are imported.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement | `6a532063f912a28e5a77296b9f737b136ba9b6028c9ba6be1cff254994a8e27b` |
| Module | `c164a2831dc04fa0fe31142ca294cba99c7827a0584e0e41c3a9da31e9d8e64b` |

Run 001 used the unchanged six-atom limit. Locked, offline metadata
and verification both exited 0 with empty stderr. All seven input hashes
matched before and after. Separate finite checks on carriers of sizes
zero through three covered 4,165 choices of R and U, including 2,904
with crossing edges, and 530,985 choices of U with an ordered pair of
agreeing relations. These checks carry no proof credit.

No old comparison was replayed. This isolated result grants no admission,
combined verification, certification or coverage credit. The pin, import
authority, Kernel and TCB are unchanged.
