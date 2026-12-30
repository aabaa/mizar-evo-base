# Partial identities, rectangular restriction and least units

[PartialIdentityRestriction](src/partial_identity.miz#L93-L125) is an
original Base comparison. Let R ⊆ A × B, U ⊆ A and V ⊆ B. Empty sets,
unused rows and columns, multiple outputs and shared values are allowed.
Write Δ(X) = {(x,x) | x ∈ X}. In the source, `composes(F,G,H)` follows
F first, so H = G ∘ F for the bounded outputs used here.

| Edges followed in order | Result |
| --- | --- |
| Δ(U), R | R ∩ (U × B) |
| R, Δ(V) | R ∩ (A × V) |
| R ∩ (U × B), Δ(V) | R ∩ (U × V) |
| Δ(U), R ∩ (A × V) | R ∩ (U × V) |

The [diagonal construction](src/partial_identity.miz#L128-L236) separates
inside X × X. Its membership law on all objects excludes extra nonpairs.
For each edge (x,z), the [first loop](src/partial_identity.miz#L252-L305)
forces the middle witness to equal x. Conversely, x itself witnesses
the path if x ∈ U. The [last loop](src/partial_identity.miz#L306-L358)
works with z ∈ V. Applying these tests to the first restrictions gives
[both orders](src/partial_identity.miz#L386-L526) without an associativity
assumption. The outputs are R or intersections with products. Every
member is therefore a pair, so the tests on all pairs determine the
sets by extensionality.

## Leastness

[Construct D](src/partial_identity.miz#L698-L734) by retaining the occupied
rows of A. The product bound gives D = dom R ⊆ A and E = ran R ⊆ B.
The theorem chooses M = Δ(D) and N = Δ(E) before U and V vary.

* [On the source side](src/partial_identity.miz#L528-L621),
  R ∘ Δ(U) = R iff D ⊆ U.
* [On the target side](src/partial_identity.miz#L623-L696),
  Δ(V) ∘ R = R iff E ⊆ V.

Each occupied coordinate supplies a witnessing edge, which any unit
must retain. Conversely, covering all such coordinates retains every
edge. Taking the supports themselves gives units. Inclusion of carriers
gives inclusion of diagonals, so M and N are least by graph inclusion
among the respective partial identities. For R empty both are empty.

## Reuse and scope

The isolated module imports only `.relations` and `.subset`. It reuses
the bounded row cut and domain argument from `4678c3b`, the diagonal cut
and membership argument from `5686bd5`, and the path, product and local
`Join` proof from `e3ccee1`. Private definitions and proof labels stay
local. No total-map unit lemma applies to arbitrary R. The old
`CompositeUnits` comparison on supplied full identities and supplied
composite sets remains closed. No old verification input was replayed.

The first complete isolated run passed on the six shared files from
Base `966bd357269e7e20ad62211fa444f634ef034749` and this module. Locked,
offline Cargo metadata and verification both exited 0 with empty stderr.
The saved comparator was `b909a5faba5cb31877c17e0d6f6359db3972eb55`,
SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
The six-atom limit was unchanged. Separate finite checks covered every
relation and pair of cuts for one pair of carriers of each size 0 through
3, giving 689 relations and 37,477 rectangle tests.

This local Draft records comparison evidence only. No ordinary admission,
combined package verification, independent certification, MML claim,
processor build, metadata adjustment, or pin change is implied.
