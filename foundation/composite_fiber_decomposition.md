# B41 · A composite point fiber as a disjoint union

[CompositeFiberDecomposition](src/composite_fiber_decomposition.miz#L102-L128)
passed its first and only isolated comparison. This original Base draft
addresses [Formal #39, B41](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8236430648).
The union, disjointness and nonemptiness clauses passed together in one
theorem. There is no separate credit for the individual clauses.

Let f map A to B and g map B to C. Each graph lies in its source × target
rectangle, has a value at every source point and is single-valued.
For any c ∈ C, put M = {b ∈ B | g(b) = c} and P = {x ∈ A | g(f(x)) = c}.
For b ∈ M, put D(b) = {x ∈ A | f(x) = b}. Then

* **P is the union of the D(b) for b ∈ M.** On all objects x, membership
  in P is equivalent to the existence of b ∈ M with (x,b) ∈ F.
  This edge is exactly the membership test for D(b).
* **Different indices give disjoint pieces.** If b,d ∈ M and b ≠ d,
  no x ∈ D(b) belongs to D(d).
* **D(b) is nonempty iff b ∈ f[A].** Thus precisely M ∩ f[A] contributes
  nonempty pieces. Distinct unused indices may both give the empty set.

For example, let f take values u,u,v on three inputs, with B = {u,v,w}.
If g sends all three middle values to c, P contains all three inputs.
The pieces have sizes 2, 1 and 0. No injectivity or surjectivity is
required. For c outside the composite image, M may be nonempty but
every selected piece is empty. Empty carriers are allowed.

## How the witnesses fit together

The proof [constructs H inside A × C](src/composite_fiber_decomposition.miz#L217-L431)
by the local path argument of [#112/B29](https://github.com/aabaa/mizar-evo-base/blob/3b4ebc4a9cee9308ed48dfa3010f9e4eca08564b/foundation/src/image_fiber_comparison.miz#L117-L417).
H is total and single-valued, with (x,c) ∈ H exactly when a path
x → b → c exists. The [point cut](src/composite_fiber_decomposition.miz#L434-L458)
separates inside the source. The graph bound removes the source guard
from the resulting membership law.

1. [UnionLaw](src/composite_fiber_decomposition.miz#L461-L545)
   retains the middle witness of the path. In reverse, the selected b
   supplies the last edge, so the two edges join to give membership in P.
2. [Active](src/composite_fiber_decomposition.miz#L548-L609)
   uses the same x to witness a member of the piece and a preimage of b.
3. [Parts](src/composite_fiber_decomposition.miz#L612-L733)
   constructs D at b and proves D ⊆ P. For d ≠ b it constructs E at d.
   A common input would force b = d by single-valuedness of F.
4. [Split and Result](src/composite_fiber_decomposition.miz#L736-L820)
   choose H once, M and P per target, and D and E only under their
   respective index guards. No family of sets or representatives is assumed.

## Comparison boundary

B38 tests singleton recovery and #112 compares equality of values.
[CompositePreimage](https://github.com/aabaa/mizar-evo-base/blob/0d82903a376c94240a7d4e94b98809c341434107/foundation/src/composite_preimage.miz#L40-L56)
already covers the inverse-image identity with supplied H. B41 uses
that membership description and constructs the disjoint pieces and
their support. FiberPartition assumes an onto map and a supplied family.
The screen covered 283 saved attempts, including 169 nonzero results,
and 297 historical Foundation source and note revisions. No equivalent
joint result or stopped target was found. All earlier STOPs stand.

| Frozen item | SHA or revision |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement SHA-256 | `5ddacac9a7ea98df2e0a6a71af7febb0b86288938e009b9075303faff867aacf` |
| Module SHA-256 | `b4091e7f0e772b876d5a40c964f0b96a49867a9a8c5220fdd16f2b806541fc30` |

Run 001 used six unchanged Base files and this module, importing only
`.relations` and `.subset`. Metadata and verification ran locked and
offline with the six-atom limit unchanged. Each exited 0 with empty
stderr. Supplemental checks covered 133,799 map pairs on carriers of
sizes 0 through 4. Only the isolated proof comparison counts here.
No replay, combined verification, admission, certification, coverage
credit, import authority, pin, Kernel, TCB, HOLD or merge change.
