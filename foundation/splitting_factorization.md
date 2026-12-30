# Unique factorization through a splitting

[SplittingFactorization](src/splitting_factorization.miz#L104) is an original
Base Draft comparison on [#92](https://github.com/aabaa/mizar-evo-base/pull/92)
at `291f3ebd8897f21d8a54fe54c6971791cebd4dd4`. Supply total maps
P on D, R from D to A and J from A to D with J ∘ R = P and R ∘ J = id A.
For every set X the following conditions are equivalent in each row.

| Total map | Invariance | Unique typed factor | Formula |
| --- | --- | --- | --- |
| F from D to X | F ∘ P = F | H from A to X with F = H ∘ R | H = F ∘ J |
| G from X to D | P ∘ G = G | K from X to A with G = J ∘ K | K = R ∘ G |

The public formula writes each equivalence in two directions. Invariance
gives a witness and uniqueness against every typed competitor satisfying
just the factor equation. Conversely **any** typed factor recovers the
formula and invariance. The two universal quantifiers are independent.
For instance, when D is empty and X is inhabited, the outgoing result
still applies even though no G exists.

## Relation to the two-splitting theorem

[SplittingMorphism in #96](https://github.com/aabaa/mizar-evo-base/blob/f3bbac6e90f18c6919eb0e141bc0d1c26c1ab445/foundation/src/idempotent_self_map_splitting.miz#L2543)
uses the same first split and a second split Q = K ∘ S with S ∘ K = id B.
For a map F satisfying F ∘ P = Q ∘ F, it constructs S ∘ F ∘ J and proves
uniqueness from either triangle. With the identity split at the target X,
the hypothesis reduces to F ∘ P = F and the retraction triangle gives
F = H ∘ R. With that split at the source X, the section triangle gives
G = J ∘ K for an invariant G. These specializations account for the
forward directions. Here each converse starts with the factor equation
alone, and neither direction requires a supplied identity graph on X.

The labels in #96 are local to its proof. This module reuses its required
[graph arguments](src/splitting_factorization.miz#L189) verbatim from
lines 2690–3098, 3130–3178 and 3209–3568 of `f3bbac6e`. It imports only
the definitions in relations and subset. No earlier theorem is cited
or run. The general two-splitting theorem and its functor laws receive
no additional credit.

## Construction and converse

The [bounded constructor](src/splitting_factorization.miz#L62) separates
paths in the product of the endpoint carriers. In the source,
`composes(U,V,W)` means W = V ∘ U. [Compose](src/splitting_factorization.miz#L275)
checks both directions of the path test on all objects, the rectangle
bound, totality and single-valuedness. The proof builds the diagonal
R ∘ J in A × A once.

* [Outgoing](src/splitting_factorization.miz#L1059) builds F ∘ J in A × X.
  Composing with R gives F ∘ P. Conversely F = H ∘ R gives
  F ∘ J = H ∘ (R ∘ J) = H, hence F ∘ P = H ∘ R = F.
* [Incoming](src/splitting_factorization.miz#L1150) builds R ∘ G in X × A.
  Composing with J gives P ∘ G. Conversely G = J ∘ K gives
  R ∘ G = (R ∘ J) ∘ K = K, hence P ∘ G = J ∘ K = G.

Each competitor therefore has exactly the paths of the constructed graph.
[Ext](src/splitting_factorization.miz#L492) uses both rectangle bounds
to prove equality as sets. A stray nonpair would escape the path tests.
No set of all maps, choice, quotient or nonemptiness premise is used.

## Saved comparison

The preflight checked the [pinned explicit proof rules](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-checker/src/source_sequent.rs#L3996-L4012)
and 257 local Base run records. Each explicit theorem needs a genuine
existential introduction, including one in a nested claim. The two
#100 inputs and the #102 input contain blocks missing it. The generic
diagnostic alone does not identify a unique cause. Here a single explicit
theorem has four introductions including the two [outgoing](src/splitting_factorization.miz#L1142)
and [incoming](src/splitting_factorization.miz#L1233) graph witnesses.
The partition-constant factorization STOP at `76de6d0` remains closed.

| Item | SHA-256 |
| --- | --- |
| Frozen public statement | `2298ca9c2cfcefcbdf9771b4eb71eac5bcf6e6382745a31370b256f855a76f38` |
| Frozen plan | `5b42445c9a407c9f32c78483f6e99eb2566d75d0ab1f5b2e79420a4be6d4f328` |
| Complete verified module | `f71f4de2ac47897f8ffa98f1a4f22e6813b94d1b4fb76fa90ebc7a49e259b264` |
| Saved b909a5f comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

The isolated package contained both manifests, lockfile, Foundation
lib.rs, the two imports and the complete module. Both commands ran
on CPU 5 with fresh directories, 55 CPU seconds, 59 wall seconds and
a 2 GiB address limit.

```sh
cargo metadata --locked --offline --format-version 1
cargo-mizar-fixed mizar verify --locked --offline --message-format json
```

**Run 001 passed.** Both commands exited 0 with empty stderr. Metadata
listed only dependency-free local base 0.1.0. Verification returned
success with no diagnostics. No correction, slice, relabeling or replay.

A separate read-only audit checked the saved statement, provenance,
inputs, witnesses, histories and results. For D and A of sizes 0–4 and X
of sizes 0–3, finite controls found 175 splits among 77,325 pairs and
checked 15,326 outgoing maps, 13,485 incoming maps and 655,605 competitors.
Controls also covered a missing unit, a wrong projection and an extra
nonpair. These checks confer no proof credit.

Comparison only. No build, external solver, new axiom, six-atom change,
admission, pin, signature, coverage, TG, Kernel, TCB or HOLD change.
