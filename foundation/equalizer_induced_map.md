# Induced maps between equalizers

[EqualizerInducedMap](src/equalizer_induced_map.miz#L176-L340) is an original
Base comparison for [B24](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8217831448).
It uses the concrete equalizer data of [#106](https://github.com/aabaa/mizar-evo-base/pull/106)
at `94b0405`. Each map is a graph bounded by its source and target
product, total on the source and single-valued. Empty carriers are allowed.

| Parallel maps | Agreement set | Inclusion |
| --- | --- | --- |
| U, V from D to E | A = {x ∈ D ∣ U(x) = V(x)} | J from A to D |
| R, S from P to Q | B = {y ∈ P ∣ R(y) = S(y)} | K from B to P |

The theorem takes these data as inputs. Each agreement test compares
whole rows. Each inclusion is a typed graph consisting of the loops
on its source. Both are part of the conclusion of #106. The proof uses
neither its universal factorization as a premise nor a supplied split.

Supply F from D to P and G from E to Q with **both** equations
G ∘ U = R ∘ F and G ∘ V = S ∘ F. The
[constructed map](src/equalizer_induced_map.miz#L2608-L2691) is

**H = F ∩ (A × B)**, the unique total map from A to B with K ∘ H = F ∘ J.

## Why the restriction works

1. [Transport agreement](src/equalizer_induced_map.miz#L1538-L1734).
   At x in A, paths through U then G and V then G have the same
   endpoints. The squares transfer this equality to paths through F
   then R and F then S. At an edge (x,y) of F, single-valuedness forces
   both midpoints to be y. The rows of R and S at y coincide, so y ∈ B.
2. [Intersect and check the triangle](src/equalizer_induced_map.miz#L1736-L2030).
   The intersection retains every required output. J forces its midpoint
   to be the input, so F ∘ J has graph H. K acts as the identity on every
   output of H. Composite equations test all pairs of objects.
3. [Cancel the inclusion](src/equalizer_induced_map.miz#L2032-L2109).
   A competitor T needs only its type and K ∘ T = F ∘ J. Thus T and H
   are both graphs of F ∘ J. Their product bounds exclude stray nonpairs,
   so equality on all pairs yields equality as sets.

## Functor laws

* [Identity](src/equalizer_induced_map.miz#L2112-L2257). Given the two
  ambient identities, both squares commute. Retyping J with target A
  gives the identity on A and satisfies the inclusion equation.
* [Composition](src/equalizer_induced_map.miz#L2260-L2496). For a third
  concrete equalizer C with inclusion O and a second commuting pair
  T, W, let L be any typed solution of O ∘ L = T ∘ K. Bounded separation
  builds T ∘ F, W ∘ G and L ∘ H. Pasting the squares gives both ambient
  equations and O ∘ (L ∘ H) = (T ∘ F) ∘ J. Uniqueness identifies L ∘ H
  with the induced restriction for the composite pair.
* [Inverse](src/equalizer_induced_map.miz#L2498-L2606). In this clause
  T and W are supplied two-sided inverses of F and G respectively.
  The reverse equations W ∘ R = U ∘ T and W ∘ S = V ∘ T are explicit
  hypotheses. Restrict T to B × A. The reverse triangle holds and the
  retained edges reverse each other, giving both identity composites.

## Comparison record

The module imports only `.relations` and `.subset`. It reuses the local
retyping argument from #106 and graph proofs from
[#96](https://github.com/aabaa/mizar-evo-base/pull/96) via
[B17](https://github.com/aabaa/mizar-evo-base/pull/107) at `38052bc`.
The screen covered 267 saved Base attempts in 24 series and 283 Foundation
source and note revisions. No duplicate or prior STOP for this target was
found. All closed inputs stayed closed.

Run 001 was the only comparison. Its isolated input contained this module
and six unchanged files from Base `966bd357269e7e20ad62211fa444f634ef034749`.
Locked, offline Cargo metadata matched the saved Base template after
substituting the isolated directory. It listed only local Base 0.1.0 with
no dependencies. Metadata and verification exited 0 with empty stderr.
The comparator reported success without diagnostics. The six-atom bound
and all seven input hashes were unchanged.

| Frozen item | Value |
| --- | --- |
| Processor revision | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement SHA-256 | `be688f7b9886a7c773bdb02a0bc784263760b41eba4de3a61bf76450ea069866` |
| Module SHA-256 | `240538cd897323f8ce2a1019aab9939b4a62bff17cfe0c572f970460b3bb4e23` |

A separate saved-data review reconstructed the full statement and checked
the witnesses and run records. Finite controls on carriers of sizes 0–2
covered 25 parallel pairs, 929 commuting pairs, 1,439 competitors, 33,533
compositions and 79 inverse pairs. These checks carry no proof credit.

Local Draft comparison only. No replay, combined verification, ordinary
admission, coverage claim, build, pin, signature, Kernel/TCB, G/F or HOLD change.
