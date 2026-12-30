# Restricting a closure to an arbitrary subset

[ClosureRestriction](src/closure_restriction.miz#L33) is an original Base
draft for [B28 in Formal #39](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8217831448).
Its first and only isolated comparison passed.

## Statement and construction

Let C be the graph of a supplied closure c on subsets of A. Every row
is a pair of subsets of A. Every subset has exactly one output, which
contains its input and has a loop in C. Outputs respect inclusion.
These are the graph conditions of [Base #93](https://github.com/aabaa/mizar-evo-base/pull/93)
with set-valued points ordered by inclusion. Quantifying directly over
sets X ⊆ A avoids constructing a carrier of all subsets.

For any S ⊆ A and X ⊆ S define

    c_S(X) = S ∩ c(X).

[Availability and uniqueness](src/closure_restriction.miz#L93) supply
an ambient value U and show independence of the row used.
[Construct](src/closure_restriction.miz#L196) gives the explicit witness
Y = S ∩ U for every such row. The construction is pointwise. It uses
only the existing relations and subset modules.

* **Extensivity and monotonicity.** Both S and U contain X. Increasing
  X increases U by monotonicity of c, and intersection preserves this
  inclusion.
* **Idempotence.** For any ambient closed F,
  S ∩ F ⊆ c(S ∩ F) ⊆ c(F) = F. Intersecting with S gives
  [c_S(S ∩ F) = S ∩ F](src/closure_restriction.miz#L143).
  Apply this with F = U, which is closed by the output loop.
* **Closed sets.** If X = c_S(X), choose F = c(X). Conversely every
  trace S ∩ F of a closed F is fixed by the preceding argument.
  The [range guard](src/closure_restriction.miz#L237) costs no extra
  hypothesis since (F,F) ∈ C already witnesses F ∈ ran C.
* **Two stages.** For X ⊆ T ⊆ S, the [second cut](src/closure_restriction.miz#L295)
  gives T ∩ (S ∩ U) = T ∩ U, exactly the direct restriction to T.

## Distinction from earlier work

[Base #95](https://github.com/aabaa/mizar-evo-base/pull/95) compares two
closures on one poset and studies commuting composition. Here a single
closure induces an operation on a smaller domain.
[Base #103](https://github.com/aabaa/mizar-evo-base/pull/103) retains
rows of an idempotent map on a forward-stable subset. For example, take
A = {0,1}, S = {0} and c(X) = X ∪ {1}. Cutting the graph to subsets of S
loses the row at ∅. B28 gives c_S(∅) = ∅ even though c(∅) = {1}.

The screen covered the other B20–B40 statements, including the static
B31 draft, and 282 prior comparison attempts. No equivalent claim was
found. The #99 generator comparison, adjoint and saturation stops remain
closed. No earlier theorem was imported or replayed.

## Comparison record

| Item | Identity or result |
| --- | --- |
| Base parent | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Module SHA-256 | `f0c31ea94791dc1f6cf83e2bdeb9aff8b290a7d42ff2c0842b5782fac4846bb4` |
| Run 001 | Locked/offline metadata and verification both exited 0 with empty stderr |

The isolated package contained the two manifests, lockfile, lib.rs,
relations.miz, subset.miz and this module. All seven hashes were unchanged
after verification. The six-atom limit stayed in force. Separate finite
controls checked 2,551 closures on labeled carriers of sizes 0–4,
202,597 restricted values and 638,905 nested cases.

Comparison only. No admission, pin, signature, Kernel, TCB or merge change.
