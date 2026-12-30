# B35 · Fixed points of opposite composites

[OppositeMapFixedPoints](src/opposite_map_fixed_points.miz#L87-L122)
is an original Base draft for [Formal #39, B35](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8221760225).
Its single isolated comparison passed. No ordinary admission or coverage
credit is claimed.

For any total maps **f from A to B** and **g from B to A**, the restrictions
of f and g give inverse bijections between the fixed points of g ∘ f and
those of f ∘ g. The two maps may have collisions and neither composite
has to be idempotent. No section or nonempty set is assumed.

## Four bounded witnesses

Write F and G for the two supplied graphs. Each has a product bound, a
value at each input and at most one value at each input. The theorem
constructs all four sets together.

| Set | Construction |
| --- | --- |
| I | All x in A with some y satisfying (x,y) ∈ F and (y,x) ∈ G |
| J | All y in B with some x satisfying (y,x) ∈ G and (x,y) ∈ F |
| X | F ∩ (I × J), a total graph from I to J |
| Y | G ∩ (J × I), a total graph from J to I |

[Separate I and J](src/opposite_map_fixed_points.miz#L289-L302)
using two-edge paths. The ambient graph bounds place the intermediate
point in the correct carrier. No composite graph needs to be supplied.

[Fix an edge (x,y) of F](src/opposite_map_fixed_points.miz#L336-L383).
If x belongs to I, the return path at x must start with this edge by
single-valuedness of F. Thus (y,x) belongs to G. Conversely, that reverse
edge gives a return path at x and, in reverse order, one at y. Therefore

    (x,y) ∈ X  ⇔  x ∈ I and (x,y) ∈ F  ⇔  (x,y) ∈ F and (y,x) ∈ G.

The [first description](src/opposite_map_fixed_points.miz#L385-L534)
shows that the rectangle retains every value on I, with uniqueness
inherited from F. Applying the same argument to G gives Y. The
[second description](src/opposite_map_fixed_points.miz#L537-L591)
shows that the two graphs are converses. Each input has a return path
and uniqueness of the second step forces every such path back to its
start. The [four witnesses](src/opposite_map_fixed_points.miz#L593-L667)
thus satisfy Y ∘ X = id on I and X ∘ Y = id on J, with both path tests
quantified over arbitrary endpoints.

If either fixed part is empty, the edge descriptions force both parts
and both graphs to be empty. For example, take f to be the identity and
g the swap on {0,1}. Both composites are the swap. Adding a third point
fixed by both maps leaves exactly that point on each side. Taking both
carriers empty also works.

## Independence and evidence

The screen covered 276 saved attempts in 33 series, 291 reachable
Foundation source and note revisions, and local drafts. The closest
overlap is the local OnCuts argument in the [B31 chain](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8219723918).
It takes the two loop sets as given. B31 obtains them as images of
induced projections under a three-map identity. Its precomparison STOP
remains in force. Here the two input graphs directly determine the sets
and the exact mutual edges. No B31 proof or stopped result is used.

Only the parent definitions in `.relations` and `.subset` are imported.
The proof uses bounded separation as in B16 (`94b0405`), the two-edge
path and retained-row arguments of B30 (`1fcc542`) and the reverse-edge
unit law of B17 (`38052bc`). These arguments are proved locally. Neither
B30's cubic equation nor B17's ambient inverse premise is used.

| Item | Identity |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement SHA-256 | `617eb75372caf5c7333ea43eeb2a1c8731d71a1a0df32c0abc9a7ddc3faf11af` |
| Source SHA-256 | `a49a25c2d1f98f9470c46063639a653438a160cde415f8b7e27cd8724e4ce084` |

Run 001 used the fixed six-atom limit. Cargo metadata and verification
both ran locked and offline, exited 0 and produced empty stderr. The
verifier reported success. A separate read-only check reconstructed the
statement and witnesses, verified the commands and result, and matched
all seven input hashes before and after. No retry, prior test replay,
pin, Kernel/TCB or HOLD change, admission or merge.

Separate finite checks covered 154,649 pairs of total maps on nested
and disjoint carriers of sizes zero through four. There were 39,292
pairs on nonempty carriers with empty fixed parts and 85,072 pairs
with both composites nonidempotent. The counts by fixed-part size
also agree with counting disjoint pairs of mutually reversed edges.
These checks are supplemental.
