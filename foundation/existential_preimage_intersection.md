# B39 · When existential preimages preserve intersections

[ExistentialPreimageIntersection](src/existential_preimage_intersection.miz#L28-L35)
passed its sole isolated comparison. This original Base draft for
[Formal #39, B39](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8221760225)
has no ordinary admission or coverage credit.

Let R ⊆ A × B. Write H(U) for the set of inputs x with an edge
(x,y) ∈ R to some y ∈ U. Then

> Every row of R has at most one output **iff**
> H(U ∩ V) = H(U) ∩ H(V) for all U,V ⊆ B.

The statement expresses equality by membership at every object x.
The product bound places every hit in A. The law for H(B) illustrates
the distinction from totality. H(B) consists of exactly the occupied
rows, so totality would require the additional equality H(B) = A.
For example, take A = {0,1}, B = {2} and R = {(0,2)}. Intersections
are preserved, yet H(B) = {0}. Empty carriers are allowed.

## Proof

1. [Project one hit](src/existential_preimage_intersection.miz#L55-L97).
   An edge into U ∩ V witnesses both separate hits for any relation.
2. [Combine two hits](src/existential_preimage_intersection.miz#L100-L168).
   If x hits U at y and V at z, row uniqueness gives y = z. Hence the
   edge to y witnesses the joint hit. An empty row is in neither preimage.
3. [Test two singletons](src/existential_preimage_intersection.miz#L171-L279).
   Suppose a row has edges to y and z. The rectangle puts both outputs
   in B. Each edge witnesses a hit on its own singleton. Preservation
   gives a hit on {y} ∩ {z}. Its witness equals both y and z, so y = z.
   In particular, two distinct outputs would give a counterexample with
   these very targets.

## Prior work and dependencies

The screen covered 277 saved attempts in 34 Base series, 291 reachable
Foundation source and note revisions, and additional local drafts. No
equivalent STOP or established full theorem was found.

* B34 compares two composites after restricting the intermediate set.
  B27 stopped on converse composites and diagonal inclusions.
  RestrictedRangeSquare tests diagonality. No such construction enters B39.
* PreimageIntersection (`5f368a0`) proves the forward law for a supplied
  total surjection. The older direct-image STOPs concern saturation or
  recovery under a surjection. Universal preimages preserve intersections
  even on branching rows.
* BoundedRelationPreimage (`0d82903`) gives the exact membership law and
  uniqueness. BoundedPreimageOperations (`767b876`) treats monotonicity,
  emptiness and unions, and notes the split-row example. B39 uses its
  exact `hits` predicate, B29's `functional_graph` (`3b4ebc4`) and B21's
  local endpoint proof (`6875233`). Singletons use `unordered_pair(y,y)`
  as in SingletonExistence (`b93c07f`).

Only [relations](src/relations.miz) and [subset](src/subset.miz) are
imported. The three private predicates expand in the public statement.
The proof assumes no other draft theorem and adds no axiom.

## Comparison record

| Item | Identity |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement SHA-256 | `446b1025be55ec13c6a97ab751320351ba9878d7787ccd42c508496b403ccd29` |
| Module SHA-256 | `46cd96e19dd47524edae2a094ed7d91488389f99085dc541024e7af8a472dbee` |

Run 001 used CPU 6 and the unchanged six-atom limit. Cargo metadata
and verification ran locked and offline. Both exited 0 with empty stderr.
Metadata listed only dependency-free local Base 0.1.0. A read-only
review reconstructed the statement and checked the seven input hashes
before and after, the commands, the single success record and the prior
records. No retry, replay, pin, Kernel/TCB change or merge.

Separate finite checks covered 2,539 relations and 148,552 target pairs
on carriers of sizes 0 through 3 with every possible overlap size.
All 2,078 branching relations failed preservation. Of the relations
that passed, 270 had an empty row. These checks give no proof credit.
