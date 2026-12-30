# B43 · Complements of existential inverse images

[FunctionalRelationComplement](src/functional_relation_complement.miz#L87-L116)
passed its first and only isolated comparison. This original Base draft
addresses [Formal #39, B43](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8236430648).
Independent review is pending.

Let R ⊆ A × B have at most one output per input. For S ⊆ B write
H(S) = {x ∈ A | ∃ y ∈ S, (x,y) ∈ R}. The domain D = H(B) consists of
the occupied rows. For all S,T ⊆ B the theorem proves

* H(B ∖ S) = D ∖ H(S)
* H(S ∖ T) = H(S) ∖ H(T)
* H(S △ T) = H(S) △ H(T)
* H(B ∖ S) = A ∖ H(S) **iff** every x ∈ A has an output in B.

The last equivalence holds for each S separately. The two sides of the
full-source equation differ by exactly A ∖ D. It therefore suffices to
have equality for even one target.

## What can fail

Take A = {a,b}, B = {u,v}, R = {(a,u)} and S = {u}. The empty row b
is absent from every H. Here D = {a}, so both H(B ∖ S) and D ∖ H(S)
are empty, while A ∖ H(S) = {b}. Difference and symmetric difference
still work. If B is empty, D is empty and totality holds exactly when
A is empty.

Instead take A = {a} and R = {(a,u),(a,v)} with the same B and S.
This row is total and violates uniqueness. It hits both S and B ∖ S,
so even the relative complement law fails. With T = {v}, the row hits
S ∖ T and S △ T, yet H(S) = H(T) = {a}. Both corresponding operations
on the preimages give the empty set.

## Witnesses and proof

1. [Support and Exact](src/functional_relation_complement.miz#L135-L212)
   separate each preimage inside A. The rectangle puts both endpoints
   of an edge in their carriers, so the same output witnesses a hit on B.
   All membership equations hold on arbitrary objects.
2. [Point](src/functional_relation_complement.miz#L214-L339) takes an
   actual edge (x,y) on an occupied row. For every target, any other witness
   z at x equals y. Conversely y itself witnesses a hit whenever y belongs to that target.
   Reading three target memberships at y transfers both Boolean laws.
   Outside D all three source memberships are false.
3. [Minus and Criterion](src/functional_relation_complement.miz#L341-L426)
   specialize difference to B and S. If the full equation holds, each
   x ∈ A hits S or B ∖ S, so x ∈ D. Conversely totality identifies D
   with A pointwise.
4. [Operations](src/functional_relation_complement.miz#L428-L511)
   chooses D once. For S,T it supplies P = H(S), Q = H(T), the target
   cuts C = B ∖ S, E = S ∖ T, J = S △ T and their preimages L,M,N.
   The differences are bounded by their left operands and J by B.
   No inverse function, family of maps or relations, choice of
   representatives, injectivity or surjectivity is assumed.

## Comparison boundary

The local screen covered 284 saved attempts (169 nonzero), 297 historical
Foundation source and note revisions, and additional drafts. No equivalent
result or stopped target was found. [#115](https://github.com/aabaa/mizar-evo-base/pull/115)
characterizes intersection preservation. PreimageRelativeComplement
(`7856854`) assumes a total surjection. BoundedPreimageDuality uses a
universal row test. The stopped fiber complement goal tests a direct
image at one output. All earlier STOPs stand.

The module imports only `.relations` and `.subset`. Local bounded
descriptions follow BoundedPreimageOperations (`767b876`),
RelativeComplement (`1273f57`) and SymmetricDifferencePartition
(`193821e`). The uniqueness predicate follows ImageFiberComparison
(`3b4ebc4`). No earlier comparison supplies an imported theorem.

| Frozen item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement | `1456c03b9f8ee1a6377038d2bf2305c8d4c7829de32bc41d9f36ac695ee1fa76` |
| Module | `2dc8f52bc26e25249e7125b3a63e2d82989917025972fe45dc2d188d460be638` |

Run 001 used six unchanged Base files and this module. Metadata and
verification ran locked and offline with the unchanged six-atom limit.
Both exited 0 with empty stderr. All conclusions passed as one theorem.
Separate finite checks covered 2,539 relations on carriers of sizes
0 through 3, including 270 single-valued examples with empty rows and
2,078 branching examples. They carry no proof credit.

No replay, combined verification, admission, certification, coverage
credit, import authority change, pin, Kernel or TCB change, or merge.
