# Morphisms of supplied splittings

[SplittingMorphism](src/idempotent_self_map_splitting.miz#L2543) is an original
Base comparison on [#92](https://github.com/aabaa/mizar-evo-base/pull/92)
at `291f3ebd8897f21d8a54fe54c6971791cebd4dd4`. The first 2,443 lines
and both imports are unchanged.

| Projection | Retraction | Section | Split equations |
| --- | --- | --- | --- |
| P on D | R from D to A | J from A to D | J ∘ R = P, R ∘ J = id A |
| Q on E | S from E to B | K from B to E | K ∘ S = Q, S ∘ K = id B |
| N on Z | T from Z to C | M from C to Z | M ∘ T = N, T ∘ M = id C |

Every graph has a rectangle bound, an output on each input and
single-valuedness. Products are tested in both directions at every ordered
pair. In the proof, `aligns(X,F,H,Y)` means F ∘ X = Y ∘ H. The third
split is used only for composition. No step selects splittings or
requires inhabited carriers.

## Construction and laws

For F from D to E with F ∘ P = Q ∘ F,
[Construct](src/idempotent_self_map_splitting.miz#L4737) separates
U = F ∘ J in A × E and H = S ∘ U in A × B using the existing
`comparison` constructor. The auxiliary graph U and the lift H are
both witnesses in the public statement.

[Stable](src/idempotent_self_map_splitting.miz#L3571) gives P ∘ J = J
and S ∘ Q = S. Hence [both triangles](src/idempotent_self_map_splitting.miz#L3824)
follow by reassociating the paths.

- K ∘ H = Q ∘ F ∘ J = F ∘ P ∘ J = F ∘ J.
- H ∘ R = S ∘ F ∘ P = S ∘ Q ∘ F = S ∘ F.

[Uniqueness](src/idempotent_self_map_splitting.miz#L4103) uses either triangle
alone. For a typed competitor X, postcompose K ∘ X = F ∘ J with S, or
precompose X ∘ R = S ∘ F with J. Both yield X = H. The rectangle bounds
exclude stray nonpairs when [Ext](src/idempotent_self_map_splitting.miz#L2993)
turns agreement on pairs into set equality.

For any typed identity graph on D, [Identity](src/idempotent_self_map_splitting.miz#L4240)
constructs R ∘ J on A, proves it is exactly the diagonal and checks both
triangles. For G from E to Z with G ∘ Q = N ∘ G, let L from B to C
satisfy the two triangles for G. The construction above supplies such
an L. [Composition](src/idempotent_self_map_splitting.miz#L4375)
constructs W = G ∘ F and V = L ∘ H. Pasting along Q, K and S gives
W ∘ P = N ∘ W, M ∘ V = W ∘ J and V ∘ R = T ∘ W respectively.
Thus V is the unique lift of W.

## Saved comparison

| Input | SHA-256 |
| --- | --- |
| Parent module | `a596360ab79ef93c3927c93f57c6bce66ca6c6c956309f8d0ddb095299f1036f` |
| Verified module | `a9154031bf29852831be23a67c32528f4e78bea04ec97904af4eb96d9bbbb0db` |
| Saved comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

The saved record identifies processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
The binary digest, native libraries and supported CLI were checked first.
The isolated package contained the two manifests, lockfile, Foundation
lib.rs, relations.miz, subset.miz and the extended proof module. Each
run had separate home, Cargo home, temporary and target directories
on CPU 10 with limits of 55 CPU seconds, 59 wall seconds and 2 GiB.

```sh
cargo metadata --locked --offline --format-version 1
cargo-mizar-fixed mizar verify --locked --offline --message-format json
```

Run 001 reported a conflicting label. Diagnostic slices 002–020 omitted
both old theorems. They isolated the expansion of nested quantifiers
and checked individual arguments. The correction renamed the label and
kept both universal laws under the graph witnesses. The public formula
stayed byte-identical. **Only run 021 supports this result.** Both commands
exited 0, metadata listed dependency-free local base 0.1.0, and verification
reported success without diagnostics.

A separate read-only audit checked the saved inputs, public formula,
witness terms, commands and results. Finite checks on sizes 0 through 3
covered 4,265 commuting maps and 44,021 typed competitors. Sizes 0 through
2 covered 522 composable pairs. Controls checked a missing split unit
and a stray nonpair.

This is Draft comparison evidence. No standalone replay of old proofs,
compilation, external solver, change to the six-atom rule, new axiom,
choice, quotient, admission, coverage, pin, Kernel or TCB change.
