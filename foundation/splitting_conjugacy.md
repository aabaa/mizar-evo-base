# Conjugacy of idempotents and their splittings

[SplittingConjugacy](src/splitting_conjugacy.miz#L201) is an original Base
Draft comparison on [#92](https://github.com/aabaa/mizar-evo-base/pull/92)
at `291f3ebd8897f21d8a54fe54c6971791cebd4dd4`. The parent is unchanged.

Let P be an idempotent total map on D. Supply U from D to E and V from E
to D with V ∘ U = id D and U ∘ V = id E. Every map has an explicit
rectangle bound on **all** its members, an output at every input and
single-valuedness. Equations test both directions at every ordered
pair. No carrier has to be inhabited.

## Construction

The [proof](src/splitting_conjugacy.miz#L3313) constructs three graphs
before quantifying over splittings. In the source `composes(F,G,H)`
means H = G ∘ F. [Compose](src/splitting_conjugacy.miz#L416) separates
the two-edge paths in the rectangle of their endpoints.

| Graph | Rectangle | Construction and laws |
| --- | --- | --- |
| W | D × E | U ∘ P = W = Q ∘ U |
| T | E × D | P ∘ V = T = V ∘ Q |
| Q | E × E | W ∘ V = Q = U ∘ T, Q ∘ Q = Q |

[Calculate](src/splitting_conjugacy.miz#L2431) also gives
V ∘ W = P = T ∘ U. In particular both squares commute, and the
reverse conjugation recovers P. For idempotence, W ∘ P = W follows
from P ∘ P = P. Hence Q ∘ W = W and Q ∘ Q = Q.

Let I and L be the subsets of D and E cut out by loops of P and Q.
The [fixed-set bijection](src/splitting_conjugacy.miz#L2898) consists of
the actual graphs F = U ∩ (I × L) and G = V ∩ (L × I).
For x in I with U(x) = y, the forward square gives a U-then-Q
path from x to y. [Single-valuedness](src/splitting_conjugacy.miz#L2545)
forces its midpoint to be y, so y lies in L. The reverse square gives
the other direction. [BackEdge](src/splitting_conjugacy.miz#L2746)
uses the ambient unit to reverse each retained edge.
[OnCuts](src/splitting_conjugacy.miz#L2816) proves both restricted maps
are total and G ∘ F = id I, F ∘ G = id L.

## Same middle set in both directions

For **every** split J ∘ R = P, R ∘ J = id A the
[transport](src/splitting_conjugacy.miz#L3028) constructs the following maps.

| Leg | Type | Construction | Recovery |
| --- | --- | --- | --- |
| S | E → A | R ∘ V | S ∘ U = R |
| K | A → E | U ∘ J | V ∘ K = J |

[Legs](src/splitting_conjugacy.miz#L2966) uses K ∘ R = W to obtain
K ∘ S = Q, and S ∘ K = R ∘ J = id A. The theorem independently
quantifies over every split of Q and proves the reversed statement.
The same A is retained throughout. These full graph equations give
recovery without quantifying over a set of splittings.

### Exact overlap with #96

[SplittingMorphism](https://github.com/aabaa/mizar-evo-base/blob/f3bbac6e90f18c6919eb0e141bc0d1c26c1ab445/foundation/src/idempotent_self_map_splitting.miz#L2543)
starts with both splits and a commuting map. Its proof labels are local.
This module uses lines 2690–4238 and 4374–4735 verbatim, including
[Induce](src/splitting_conjugacy.miz#L2089), and lines 1159–1257
(ReturnLaw) from its #92 prefix. The saved audit compares these blocks
with the exact #96 run 021 source. No second general theorem is stated.

[InducedRule](src/splitting_conjugacy.miz#L3187) applies that argument
with B = A, ambient map U, intermediate graph K = U ∘ J, and
H = R ∘ J = S ∘ K. Thus the induced graph is the diagonal on A.
The conclusion includes both triangles K ∘ H = U ∘ J and
H ∘ R = S ∘ U. Either triangle forces a typed competitor X to equal H.
The correspondence follows inside the proof. There is no new credit
for the general lift, its uniqueness or its functor laws.

## Saved comparison

| Input | SHA-256 |
| --- | --- |
| Frozen public statement | `f97e539305656a6984a74e7819453f3ffd9bb6080be55ee3adc9a3637c73e791` |
| Frozen plan | `003d9e8f567e760492dde068c53f32fe9fd3b4734379768458d9615e4080a525` |
| #96 module | `a9154031bf29852831be23a67c32528f4e78bea04ec97904af4eb96d9bbbb0db` |
| Complete verified module | `a3840ee0b650045f20baf72b081d47ed03b28f17f0cf32e21ae82d2c916a2bdb` |
| Saved comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

Preflight reviewed 260 saved runs in 17 series. All prior STOPs remain
closed. Both #100 inputs and #102 contain explicit theorem blocks
without a required existential introduction. The [pinned input rule](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-checker/src/source_sequent.rs#L3996-L4012)
suffices to reject those inputs. Their diagnostics do not locate a unique
cause. The complete new theorem has seven genuine `take` steps. Static
checks covered active labels, introductions and final expansion.
As in #96, inlining the competitor quantifier under its witnesses in
the private definition keeps X after H. The public formula stayed frozen.

The saved record identifies processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
The isolated input comprised both manifests, Cargo.lock, Foundation
lib.rs, relations.miz, subset.miz and the complete new module. The
commands used fresh home, Cargo home, temporary and target directories,
CPU 5, 55 CPU seconds, 59 wall seconds and a 2 GiB address limit.

```sh
cargo metadata --locked --offline --format-version 1
cargo-mizar-fixed mizar verify --locked --offline --message-format json
```

**Run 001 passed.** Both exits were zero with empty stderr. Metadata
listed only local base 0.1.0 with no dependencies. Verification returned
success without diagnostics. No correction, diagnostic slice or replay.

An independent read-only script checked the saved inputs, chronology,
commands, results, formula, witnesses and exact reuse. Separate finite
controls on sizes 0–4 found 175 splits in 77,325 pairs. They checked
1,052 conjugations, 3,688 split round trips and 200,116 competitors.
Controls covered each missing inverse equation, non-idempotence, a missing
split unit and a stray nonpair. These counts give no proof credit.

Local Draft comparison only. No choice, quotient, set of all maps,
build, external solver, new axiom, six-atom change, admission, coverage,
pin, Kernel or TCB change.
