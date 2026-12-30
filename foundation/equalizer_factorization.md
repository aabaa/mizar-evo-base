# Equalizers of supplied parallel maps

**Draft comparison · passed on run 001.**
[EqualizerFactorization](src/equalizer_factorization.miz#L139-L183) is an
original Base result for [B16](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8213587840)
on [Base #90](https://github.com/aabaa/mizar-evo-base/pull/90) at
`57450459fc8ba44c3e7c044b5e119d836e2c13de`.

Supply two total maps u, v from D to E. There is a subset A of D and
an inclusion j from A to D such that

* A consists exactly of the y in D with u(y) = v(y).
* u ∘ j = v ∘ j.
* For every set X and total f from X to D with u ∘ f = v ∘ f, there is
  a unique total h from X to A with j ∘ h = f. Its graph is f itself.

The witnesses A and j precede X and f. No splitting, choice, set of
all maps or nonemptiness hypothesis is needed. If A is empty, an
equalizing f forces X to be empty and its unique factor is empty.

## Construction and proof

A typed graph lies in the product of its source and target, has a value
at every source element and is single-valued. Composite equations test
paths at **all** pairs of objects. In the source, `composes(H,J,F)`
means F = J ∘ H.

1. [Separate A in D](src/equalizer_factorization.miz#L56-L72) by equality
   of the two rows at y. Since each row at y in D contains exactly one
   value, this tests agreement. [Separate J in A × D](src/equalizer_factorization.miz#L74-L94)
   by the loops at members of A. The [inclusion proof](src/equalizer_factorization.miz#L430)
   uses A ⊆ D to show that the rectangle contains every such loop.
   Each path through J can keep its midpoint when U and V are
   [interchanged](src/equalizer_factorization.miz#L622).
2. [Fix an edge (x,y) of F](src/equalizer_factorization.miz#L700).
   For every z, an edge (y,z) of U gives a path from x to z through F
   and U. Conversely any such path has midpoint y by functionality of F.
   The same holds for V. Equal composite paths therefore imply equality
   of the rows at y, so y belongs to A.
3. [Retype F](src/equalizer_factorization.miz#L524) by decomposing each
   member using the original X × D bound and proving it lies in X × A.
   Totality and functionality carry over. Composing with J leaves this
   graph unchanged. Any [typed competitor T](src/equalizer_factorization.miz#L795)
   with J ∘ T = F also has J ∘ T = T. The rectangle bounds exclude stray
   nonpairs, so equality of the pair tests gives T = F as sets. The
   competitor has no hypothesis that it equals the proposed witness.

## Identity case and overlap with B14

For E = D, U = P and V = id D, [agreement is exactly a loop](src/equalizer_factorization.miz#L820).
A loop suffices because P is single-valued. If P ∘ P = P, every
edge (x,y) factors through P twice. Its intermediate value must be y,
so P fixes y. Conversely a fixed point is its own preimage. Thus the
**same A** has both [membership laws from #90](src/idempotent_self_map_splitting.miz#L126-L131),
giving A = Fix(P) = ran(P). Idempotence matters for the range equation.
A transposition on two points has full range and no fixed point.

For #90's canonical split, R is P with target A and J is the inclusion.
The incoming law of [B14](https://github.com/aabaa/mizar-evo-base/blob/e3ccee13828d4bab7b6d45ba48a47262362ff955/foundation/src/splitting_factorization.miz#L1150)
gives R ∘ F for P ∘ F = F. This is precisely the graph F above.
That special case receives no additional credit. B16 covers arbitrary
parallel maps without split data. The local proofs Ends, Join, Peel,
Ext and RightUnit reuse B14 lines 189–253, 491–598 and 852–922 verbatim.
The diagonal construction adapts the [bounded diagonal](https://github.com/aabaa/mizar-evo-base/blob/5686bd5733c05520f8a81a61c43126ba437923dc/foundation/src/diagonal_relation.miz#L5-L71).
No earlier theorem was cited or rerun.

## Saved verification

Preflight checked prior STOP notices and 259 saved Base runs in 16
series. The [pinned proof reader](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-checker/src/source_sequent.rs#L3996-L4012)
requires a genuine `take` in every explicit theorem, including introductions
inside local claims. The old #100 and #102 inputs contain blocks lacking
one. Their diagnostics alone do not localize a failure. This theorem
has seven such statements, including the [factor](src/equalizer_factorization.miz#L814)
and [both bounded witnesses](src/equalizer_factorization.miz#L1017).

| Frozen item | SHA-256 |
| --- | --- |
| Public statement | `135a5c29eb1d194f0eb702709f23fa91b25a3eadb456ca0f4ecb8739cfaf80f7` |
| Plan | `d74a47754c3facba3cfe725812ceb19f5dfac3a986ae6626618744908db2471f` |
| Complete module | `3fe9fcabd631304befaa16db1b1228248538c1b00f06aa1621b3d698dfabae12` |
| Saved b909a5f comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

The isolated input contained both manifests, Cargo.lock, Foundation
lib.rs, relations.miz, subset.miz and the complete new module. Both
commands used fresh directories, CPU 5, a 55 CPU second limit, 59 wall
seconds and a 2 GiB address limit.

```sh
cargo metadata --locked --offline --format-version 1
cargo-mizar-fixed mizar verify --locked --offline --message-format json
```

Both exited 0 with empty stderr. Metadata listed only local Base 0.1.0
with no dependencies. Verification returned success with no diagnostics.
No correction, slicing or replay.

A separate read-only script checked the saved statement, witnesses,
input hashes, provenance, commands and results. For carrier sizes 0–3,
finite controls checked 910 parallel pairs, 33,290 incoming maps and
93,764 competitors. Exactly 6,308 incoming maps equalized, each with one
factor. Independent counts agreed. Negative controls covered a multivalued
incoming relation, an extra nonpair and the transposition. These controls
carry no proof credit.

Comparison only. No new axiom or change to the six-atom bound, admission,
coverage, pins, signatures, TG, G/F, Kernel, TCB or HOLD.
