# B37 · The largest common partial map

[CommonPartialMap](src/common_partial_map.miz#L94-L110) passed its first
and only isolated comparison. This is an original Base draft for
[Formal #39, B37](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8221760225).
It carries no ordinary admission or coverage credit.

For total maps with graphs F, G ⊆ A × B, write H = F ∩ G. Then H is
single-valued, and every K contained in both graphs satisfies K ⊆ H.
Thus H is the greatest common partial map under graph inclusion.

The theorem constructs the domain D of H and the equalizer E separately.
They satisfy

    D = E = {x ∈ A | F(x) = G(x)}
    H = F ∩ (D × B) = G ∩ (D × B).

For instance, on A = {0,1}, let F be the identity and G be constant
with value 0. Then D = {0} and H = {(0,0)}. If the maps disagree
everywhere, H and D are empty. Empty carriers are allowed.

## Proof

1. [Intersect the graphs](src/common_partial_map.miz#L219-L305).
   Inclusion in F gives the product bound and single-valuedness.
   The greatestness proof works for every set K below both graphs.
2. [Construct both subsets of A](src/common_partial_map.miz#L112-L216).
   The domain cut retains occupied rows of H. The product bound excludes
   occupied rows outside A. The equalizer cut compares the entire F and G
   rows at each input in A.
3. [Identify the cuts](src/common_partial_map.miz#L308-L527). At a common
   edge (x,y), functionality of each graph forces its row to be exactly
   {y}. Conversely, if the rows agree at x ∈ A, totality of F supplies
   a value that also belongs to the G row. This witnesses x ∈ D.
4. [Recover the restrictions](src/common_partial_map.miz#L530-L676).
   For either original graph R, every R-edge at x ∈ D must coincide
   with the H-edge there by single-valuedness of R. Both H and the
   rectangle cut lie in R. Decomposing each member of R using A × B
   extends this pair test to all objects and gives equality of sets.
   [The final witnesses](src/common_partial_map.miz#L678-L781) use only
   the two input graphs and their carriers.

## Reuse and STOP screen

The two saved successful inputs matched the local revisions and all six
shared files. The module uses [#106 at 94b0405](https://github.com/aabaa/mizar-evo-base/blob/94b0405b9d8355ecf66410ce4daf3dfcb4604e60/foundation/src/equalizer_factorization.miz#L55-L72)
for the bounded agreement cut and [#110 at 6875233](https://github.com/aabaa/mizar-evo-base/blob/6875233d3e5585f2457a64fe8a8a13b20bec2813/foundation/src/partial_identity.miz#L697-L734)
for occupied rows, along with its endpoint and rectangle tests. The
intersection bounds follow the definition argument of `2bca74b`.
All supporting proofs are local. Only [relations](src/relations.miz)
and [subset](src/subset.miz) are imported. No new axiom.

The screen covered 279 saved Base attempts across 36 series, 297 reachable
Foundation source and note revisions, and additional local drafts and
STOP notices. No equivalent full result or known common failing step
was found. B22's disjoint union, the directed union work, the projected
family problem and B32's equalizer transport under composition are
separate claims. All STOPs remain closed.

## Comparison evidence

| Item | Identity |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement SHA-256 | `cc1e3cd957e979a7bffafb901f9678fc560a411b9d62df96ea34ad642542c3e6` |
| Module SHA-256 | `8c63da61b0b68a3fa7d9dac2083da05f2289a1f344a529a9984ce280f1c74f52` |

Before proof creation a local provenance script referenced a stale B17
filename. The corrected check confirmed B16 and B21 before reservation.
Run 001 used CPU 6 with the unchanged six-atom limit. Locked, offline
Cargo metadata and verification exited 0 with empty stderr. Metadata
listed only dependency-free Base 0.1.0. A read-only audit reconstructed
the public statement and checked all seven input hashes before and after,
the commands and the single success record. No retry, old replay,
pin change, Kernel or TCB change, or merge.

Separate finite checks covered 3,435 map pairs and 196,256 candidate
partial maps on carriers of size 0 through 3 with every overlap size.
There were 1,028 empty equalizers. These checks give no proof credit.
