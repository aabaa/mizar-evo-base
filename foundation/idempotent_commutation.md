# B36 · When a map commutes with an idempotent

[IdempotentCommutation](src/idempotent_commutation.miz#L126-L157) is an
original Base draft for [Formal #39, B36](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8221760225).
Its first and only isolated comparison passed.

Let **e and u be total maps from A to A** with **e² = e**. Write I for
the fixed points of e. Then **u ∘ e = e ∘ u** if and only if both
conditions hold.

1. For every c in I, u(c) belongs to I.
2. For all a and b in A, e(a) = e(b) implies e(u(a)) = e(u(b)).

The second condition allows u to move a whole fiber into a different
fiber. It does not require u to be injective, surjective or idempotent.

## Witnesses and exact equations

The only inputs are A and the graphs E and U. Each graph is bounded by
A × A, total on A and single-valued. The square law tests both directions
of E = E ∘ E on arbitrary endpoints. [Result](src/idempotent_commutation.miz#L1236)
introduces three sets together.

| Set | Bound | Construction |
| --- | --- | --- |
| I | A | The points c with (c,c) ∈ E |
| H | A × A | All pairs (x,z) with a path x → y → z through U then E |
| R | I × I | U ∩ (I × I) |

H is always a total map. The theorem tests commutation by asking whether
H is also exactly the graph of E followed by U. It tests preservation
of fibers by comparing the entire H-rows of any two inputs with a common
E-value. Those rows are singletons on A.

**Condition 1 alone** gives a total map r from I to I with graph R.
For arbitrary objects x and z, (x,z) ∈ R iff x ∈ I and (x,z) ∈ U.
Consequently r agrees with u on I. Under commutation the additional
equation is **r ∘ e = e ∘ u**, with e viewed as mapping into I.
In graph terms, (x,z) ∈ H iff some c has (x,c) ∈ E and (c,z) ∈ R.
Thus for the inclusion i of I into A, both i ∘ r = u ∘ i and
r ∘ e = e ∘ u hold. The two membership equivalences express these
laws without requiring an inclusion graph as input.

## Proof

[Evaluate and Recover](src/idempotent_commutation.miz#L583-L703)
read a composite at any first edge and reconstruct it from those rows.
The converse uses the bound on H to locate the input and totality of
the first map to supply the intermediate point. [Project](src/idempotent_commutation.miz#L706)
uses the square law at x → c to obtain c → c, so every output of e is in I.

* [Necessity](src/idempotent_commutation.miz#L762). If e(x) = c, the
  H-row at x has value u(c). This gives equal H-rows throughout the
  fiber. At a fixed x it gives e(u(x)) = u(x).
* [Sufficiency](src/idempotent_commutation.miz#L908). Under condition 1,
  the H-row at each fixed c equals the U-row there. For c = e(x),
  idempotence gives e(c) = c. [Apply condition 2](src/idempotent_commutation.miz#L996)
  to x and c. The H-row at x is therefore the U-row at c, as required.
* [Compatibility](src/idempotent_commutation.miz#L1109). Every possible
  intermediate c of E followed by U lies in I. The restriction keeps
  its entire U-row, giving exactly the same composite H.

For e = (0,1,0) on {0,1,2}, u = (0,1,1) preserves the fixed part but
separates the fiber {0,2}. The constant map to 2 preserves fibers but
leaves the fixed part. The map (1,0,1) commutes and swaps the two fixed
points. All constructions also work for A empty.

## Scope and evidence

[Base #91](https://github.com/aabaa/mizar-evo-base/pull/91) at
`bf760cf` studies absorption and the common fixed part of commuting
idempotents. [Base #112](https://github.com/aabaa/mizar-evo-base/pull/112)
at `3b4ebc4` tests equality of fibers after postcomposition using
injectivity on an image. Neither supplies this criterion for arbitrary u.
The screen covered 278 saved attempts in 35 series, 297 reachable
Foundation source and note revisions and 94 additional local files.
No equivalent STOP was found. B20, B22, B25–27, B31, B32 and earlier
STOPs remain closed.

Only `.relations` and `.subset` are imported. The proof uses local
composition and invariant restriction arguments from B30 (`1fcc542`)
and the fixed cut from B17 (`38052bc`). All required arguments are
checked in this module. No cubic law on u, supplied factorization,
quotient or new axiom is used.

| Item | Identity |
| --- | --- |
| Base parent | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Public statement SHA-256 | `67df1bab2fb8d2831e14dece7a6ab2d1c05c9ec27fc7941aa8de84cefed2e4f0` |
| Module SHA-256 | `fa57afa529aeb015ff72ad4bda3c0f45555f283907575f906b8ae899a8d10600` |

Run 001 used the unchanged six-atom limit. Locked offline Cargo metadata
identified only dependency-free local Base 0.1.0. Metadata and verification
exited 0 with empty stderr. The verifier reported success. A read-only
review reconstructed the public formula, checked the witnesses and
matched all seven inputs before and after comparison.

Separate finite checks covered 623,280 pairs on sizes zero through five.
Of 28,096 commuting pairs, 19,812 had nonidempotent u. Counting maps by
fiber sizes independently reproduced the commuting totals. These checks
are supplemental. Local comparison only. No retry, old proof replay,
admission, coverage, pin, Kernel, TCB or HOLD change.
