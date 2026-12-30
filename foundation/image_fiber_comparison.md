# When composition preserves equality of values

[ImageFiberComparison](src/image_fiber_comparison.miz#L92-L114) is a local
Base Draft for [B29](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8219723918).
Let f map A to B and g map B to C. Each graph lies in its source × target
rectangle, has a value at every source element and is single-valued.
These are the only hypotheses.

The proof [constructs three sets](src/image_fiber_comparison.miz#L1038-L1089)
by bounded separation.

| Set | Bound | Membership test |
| --- | --- | --- |
| H | A × C | (a,z) lies in H iff some u satisfies F(a,u) and G(u,z) |
| P | A × A | f(a) = f(b) for the two coordinates a,b |
| Q | A × A | g(f(a)) = g(f(b)) for the two coordinates a,b |

Here F(a,u) means (a,u) ∈ F, and likewise for G. H is a total graph
from A to C. Both equality relations use the
[Base #108 equality pair](https://github.com/aabaa/mizar-evo-base/blob/5cea760739d13e7f0a599cde817012c3f916dc21/foundation/src/bounded_pullback.miz#L47-L60)
with the same map in both slots. The membership tests compare whole
rows, which are singletons on A. The bounds exclude stray nonpairs.

**P ⊆ Q always. Q ⊆ P holds exactly when g is injective on f[A].**
In particular, this criterion decides whether P = Q.

1. [Forward inclusion](src/image_fiber_comparison.miz#L737-L788).
   Given a common f-value c, take one output of g at c. Both inputs
   reach that output through c.
2. [Necessity](src/image_fiber_comparison.miz#L791-L900).
   If u and v in the range of F have the same g-value, take a preimage
   a of u and b of v. The pair (a,b) belongs to Q, hence to P under
   reverse inclusion. Equality of the F-rows and single-valuedness give
   u = v.
3. [Sufficiency](src/image_fiber_comparison.miz#L903-L1035).
   For a shared composite output, unpack both paths. Each middle
   point belongs to the range of F by the first edge of its path.
   Injectivity there identifies the two points and gives a shared
   f-value. The [inclusion argument](src/image_fiber_comparison.miz#L552-L661)
   decodes every member of the bounded pair set.

If f[A] is empty, A is empty, both relations are empty and the
injectivity test is vacuous. For a nonempty example, take f with values
(u,u,v) on three distinct inputs and B = {u,v,w}. If g takes values
(0,1,0) on (u,v,w), the collision between u and w leaves P = Q even
though neither map is injective. Changing g(v) to 0 adds pairs to Q
between the first two inputs and the third.

## Comparison record

This original proof imports only `.relations` and `.subset`. It uses
local steps from #108 (`5cea760`), B23 (`d604466`) and B24 (`cf1833a`).
It assumes no earlier comparison theorem, projection, quotient or choice
of representatives. The prior screen covered 271 saved attempts in 28
Base series and 287 reachable Foundation source and note revisions.
EQREL_1 T57 already gives a forward inclusion for one fiber on inhabited
carriers. TransversalLift tests a selected fiber for two surjections.
Neither requires this comparison of both constructed relations. Earlier
composition, saturation, transport and factorization STOPs remain closed.

| Frozen item | Value |
| --- | --- |
| Base parent | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement SHA-256 | `4be28afdff22a1358baacffbfc38084db19136ee5726d110f1d10f29828789b4` |
| Module SHA-256 | `e7e3e2b29fbf1dde882963cf12fa4f3271349a20723d944e65dfd6d79449ad60` |

Run 001 was the sole isolated comparison. Locked, offline Cargo metadata
matched the saved template after directory substitution and listed only
dependency-free local Base 0.1.0. Metadata and verification exited 0 with
empty stderr. Verification reported success. The six-atom limit, comparator
and seven input hashes were unchanged.

Separate finite checks covered all 133,799 composable map pairs on one
carrier of each size 0 through 4, including 499 empty images and 66,580
strict inclusions. These checks give no proof credit. Comparison only.
No ordinary admission, independent certification, coverage credit, replay,
full run, merge, pin or HOLD change.
