# Two-sided absorption and the meet of commuting idempotents

[IdempotentAbsorptionMeet](src/idempotent_absorption_meet.miz#L66) is an
original Base Draft comparison for [B15](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8213587840)
on [#91](commuting_idempotent_self_maps.md) at
`bf760cf9105e43f5f73b35a8a9b110302482474e`.

Fix any set D, possibly empty. Each map is a subset of D × D with
exactly one output per input in D. The subset condition is #91's row
guard expanded by SubsetDef and CartesianProductDef. It excludes stray
nonpairs. In this note XY means X ∘ Y. In the proof, `composes(Y,X,Z)`
lists the edges in traversal order and means Z = XY.

For idempotent self-maps define **E ≤ F iff FE = E and EF = E**.
The theorem proves a partial order and, whenever PQ = QP, constructs
**P ∧ Q = PQ**. All quantifiers range directly over sets or objects.
There is no set of all maps or order on D. [#95](https://github.com/aabaa/mizar-evo-base/pull/95)
uses a pointwise order on closures and proves a join.

## Mathematical proof

* [Reflexivity](src/idempotent_absorption_meet.miz#L936) follows twice from E² = E.
* [Antisymmetry](src/idempotent_absorption_meet.miz#L945) follows from
  E = FE = F under mutual absorption. Both bounded graphs describe the
  same paths, so [extensionality](src/idempotent_absorption_meet.miz#L492)
  gives equality as sets.
* [Transitivity](src/idempotent_absorption_meet.miz#L839) follows from
  GE = G(FE) = (GF)E = FE = E and EG = (EF)G = E(FG) = EF = E
  whenever E ≤ F and F ≤ G.

[Construct C](src/idempotent_absorption_meet.miz#L981) by retaining
(x,z) in D × D exactly when some y gives a Q edge from x to y and a P
edge from y to z. [Compose](src/idempotent_absorption_meet.miz#L275)
proves totality and functionality. Commutation gives C = PQ = QP.
Then PC = P²Q = C and CP = QP² = C. Exchanging P and Q gives
QC = CQ = C. These are the [two lower-bound tests](src/idempotent_absorption_meet.miz#L866).

For any R satisfying the four lower-bound equations,
[regroup the two paths](src/idempotent_absorption_meet.miz#L893) to get

    CR = P(QR) = PR = R,
    RC = (RP)Q = RQ = R.

This calculation uses no commutation hypothesis on R and does not
require R² = R. Taking R = C now gives C² = C. Thus C is an idempotent
lower bound, and the same calculation gives R ≤ C for
[every idempotent lower bound](src/idempotent_absorption_meet.miz#L1049).
The [witness](src/idempotent_absorption_meet.miz#L1061) depends only on D, Q and P.

Both equations matter. On {0,1,2}, let E and F fix 0 and 1 and send
2 to 0 and 1 respectively. Then FE = E and EF = F despite E ≠ F.
For the opposite one-sided test, distinct constant maps give EF = E
and FE = F. Either one-sided order would fail antisymmetry.

## Comparison record

The new module imports only relations and subset. It proves the needed
local graph claims using the corresponding proof blocks of
[#96](https://github.com/aabaa/mizar-evo-base/blob/f3bbac6e90f18c6919eb0e141bc0d1c26c1ab445/foundation/src/idempotent_self_map_splitting.miz#L2690)
verbatim. These claims have local scope. No prior theorem or comparison
result is taken as a premise. The #91 module is unchanged.

Before verification the review covered 258 saved runs and the prior
STOP records, including #99, #100 and #102. The public formula and
plan were frozen. The static check covered the explicit proof rule,
three genuine witness introductions, all 170 proof blocks and the
expansion into the frozen statement.

| Record | SHA-256 |
| --- | --- |
| Statement | `5603d283e9d5fb472b722e6f38d3615900c88b700b661a7ed99faae75fe5eb07` |
| Plan | `a588015de83c9f3c77bb5505fb1da118e17a20dfb3d87f2590c9ed2711b845b7` |
| Complete module | `dcb40fdd674a8d26e1190428c8f39dbd4f3fdc555c5b20f5d108a725a173df9c` |
| Fixed comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

Saved provenance identifies processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
Run 001 used a fresh isolated package containing the manifests, lock,
lib.rs, two definition modules and the new proof. Both commands exited
0 with empty stderr. Metadata listed only local Base 0.1.0 with no
dependencies. Verification reported success with no error.

```sh
cargo metadata --locked --offline --format-version 1
cargo-mizar-fixed mizar verify --locked --offline --message-format json
```

The first complete run closed the comparison. No correction, slicing
or old test replay. A separate read-only audit reconstructed the formula
and checked the saved sources, hashes, commands and results. Finite
controls on carriers of sizes zero through six found 1,309 idempotents
among 50,070 self-maps. For all 122,273 commuting ordered pairs, the
lower set of the product was exactly the intersection of both lower
sets computed over all idempotents. These controls carry no proof credit.

Comparison only. Six atoms unchanged. No new axiom, choice, build,
external solver, ordinary admission, pin, signature, TG, Kernel, TCB,
HOLD or coverage change.
