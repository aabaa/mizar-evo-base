# Uniqueness of a splitting

[SplittingUniqueness](src/idempotent_self_map_splitting.miz#L1817) is an
original Base comparison on Draft #90 at
`57450459fc8ba44c3e7c044b5e119d836e2c13de`. The first 747 lines are
unchanged. The extension shares the module's private definitions for
self-maps, functionality, paths and diagonals. It adds no import.

## Statement

Write I for `graph_range(P)`. The theorem takes a total self-map P of D.
The first split uses A as its carrier. The second uses B.

| Carrier | Retraction | Section | Equations |
| --- | --- | --- | --- |
| A | R from D to A | J from A to D | J ∘ R = P and R ∘ J = id A |
| B | S from D to B | K from B to D | K ∘ S = P and S ∘ K = id B |

Every map has an explicit bound on all its rows, an output for each
input and single-valuedness. Every composition equation tests both
directions at all ordered pairs. The public statement requires neither a
separate idempotence assumption nor a nonempty carrier.

The first split alone gives the bijection J from A onto I. Its inverse
is the set U = R ∩ (I × A). The conclusion gives the full converse
relation between J and U, types both maps, and proves both identities.
Indeed, if J(a) = y, the unit at a gives R(y) = a, hence P(y) = y.
Conversely every output of P comes from J, so it has such a loop.
For y in I, J(R(y)) = P(y) = y. See [Image](src/idempotent_self_map_splitting.miz#L2622).

With the second split the proof constructs two bounded graphs. In the
source, `composes(F,G,H)` means H = G ∘ F.

| Comparison | Section triangle | Retraction triangle | Inverse law |
| --- | --- | --- | --- |
| H = S ∘ J from A to B | K ∘ H = J | H ∘ R = S | L ∘ H = id A |
| L = R ∘ K from B to A | J ∘ L = K | L ∘ S = R | H ∘ L = id B |

[Compose](src/idempotent_self_map_splitting.miz#L2244) separates paths
in the product of the endpoint carriers. [Pair](src/idempotent_self_map_splitting.miz#L3316)
supplies both graphs. [Compare](src/idempotent_self_map_splitting.miz#L2982)
proves the two triangles and uniqueness. The section triangle alone
forces a competing total map T from A to B to equal S ∘ J, since
S ∘ K = id B. The reverse direction is symmetric.
[Ext](src/idempotent_self_map_splitting.miz#L2457) uses the rectangle
bounds to turn agreement on pairs into equality on every object.
Without those bounds an extra nonpair could evade all pair tests.

## Saved comparison and review

This record applies only to [#92](https://github.com/aabaa/mizar-evo-base/commit/291f3ebd8897f21d8a54fe54c6971791cebd4dd4).
The source links above point to the joined draft, which has had static review only.

| Item | SHA-256 |
| --- | --- |
| Parent module | `d653198c2e3de4eb1b7769adc2f896032b117b06bb514d559e3f8dbbcd28ab48` |
| Verified module (#92 only) | `a596360ab79ef93c3927c93f57c6bce66ca6c6c956309f8d0ddb095299f1036f` |
| Saved comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

The saved dev3 binary matched the recorded identity for
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. Its x86-64 libraries
resolved and its help text matched the saved CLI reference. The
processor revision comes from the saved provenance record.

Each scratch package contained the workspace manifest and lock, the
Foundation manifest and lib.rs, the two ordinary imports relations.miz
and subset.miz, and the proof module. The commands used fresh home,
Cargo home, temporary and target directories on CPU 10, with 55 CPU
seconds, 59 wall seconds and a 2 GiB address-space ceiling.

```sh
cargo metadata --locked --offline --format-version 1
cargo-mizar-fixed mizar verify --locked --offline --message-format json
```

The initial group check reported an unproved theorem. Scoped checks
isolated a failure when expanding the conclusion. The correction groups
the competing-map quantifiers with the existential graph witnesses.
The public statement stayed byte-identical. In run 010 both commands
exited 0. Metadata listed only local base 0.1.0 with no dependencies.
Verification returned success with no diagnostics.

The separate saved review checks the parent, input hashes, complete
public formula, witness terms, recorded commands and results. Finite
checks for carrier sizes 0 through 4 enumerated 77,325 candidate
retraction and section pairs, 175 splits, 1,179 ordered pairs over
common projections, and 160,599 typed competitors. They also tested
the missing unit, different projections and an extra nonpair.

Only run 010 supports this comparison. The old theorem ran solely as
the unchanged prefix of the extended module. No standalone retry of
earlier work, compilation, external solver, new axiom, choice, quotient
or change to the six-atom rule was used. This is local Draft evidence.
It makes no admission, coverage, pin, Kernel or TCB change.
