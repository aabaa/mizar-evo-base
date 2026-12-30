# Componentwise splitting of a product

[ProductSplitting](src/product_splitting.miz#L77) is an original Base Draft
comparison on [#92](https://github.com/aabaa/mizar-evo-base/pull/92)
at `291f3ebd8897f21d8a54fe54c6971791cebd4dd4`.

## Statement and construction

The two supplied splittings may use different carriers. Write X = D × E
and Y = A × B. The last column lists the three graphs constructed together.

| Role | First input | Second input | Witness |
| --- | --- | --- | --- |
| Self-map | P on D | Q on E | T on X |
| Retraction | R from D to A | S from E to B | U from X to Y |
| Section | J from A to D | K from B to E | V from Y to X |

Each graph has a bound on **all** its members, an output for every input
and at most one output at any key. The inputs satisfy J ∘ R = P,
R ∘ J = id A, K ∘ S = Q and S ∘ K = id B. The conclusion gives
**V ∘ U = T**, **U ∘ V = id Y** and **ran T = ran P × ran Q**.
Both equations are equivalences at arbitrary objects, with the carrier
guard on the identity. Here ran is Base `graph_range`.

[GridDef](src/product_splitting.miz#L70) separates rows in the rectangle
of the specified source and target. For each row of the table, write F
and G for the inputs and H for the witness. The public formula gives

    H((x,y),(u,v))  iff  F(x,u) and G(y,v).

These three joint equivalences express compatibility with both projections.
For instance U sends (x,y) to (a,b) exactly when R sends x to a and S
sends y to b. Hence π₁ ∘ U = R ∘ π₁ and π₂ ∘ U = S ∘ π₂, taking the
projections on the appropriate products. The bounds exclude nonpair rows.
The proof needs no additional projection graphs.

* [Construct](src/product_splitting.miz#L162) pairs supplied outputs.
  Decomposing both proposed values gives uniqueness in each coordinate.
* [Image](src/product_splitting.miz#L436) projects an actual edge in one
  direction and pairs independent preimages in the other. Agreement
  at every object yields set equality.
* [Paths](src/product_splitting.miz#L648) decomposes a bounded middle
  point or pairs the two component middle points. [Equations](src/product_splitting.miz#L796)
  uses this twice. The endpoint bounds account for objects outside the
  products. [Product](src/product_splitting.miz#L1057) takes the three cuts.

If D is empty, totality of J into D forces A empty. Likewise an empty E
forces B empty. Then X, Y, all three graphs and both sides of the range
equality are empty. No inhabitant or surjectivity of a projection is assumed.

## Prior results and limits

* Base [#10](https://github.com/aabaa/mizar-evo-base/pull/10) uses the
  Kuratowski pair and product membership from the same constructors.
  [#11](https://github.com/aabaa/mizar-evo-base/pull/11) requires
  inhabitance for recovery of the full right factor by range.
  [#14](https://github.com/aabaa/mizar-evo-base/pull/14) treats product
  uniqueness. [#15](https://github.com/aabaa/mizar-evo-base/pull/15)
  includes relation projections and composition fibers. Its combined
  trial 49 remained unproved. [#17](https://github.com/aabaa/mizar-evo-base/pull/17)
  trial 07 gives empty witnesses for membership laws. Its other stopped
  branches remain closed.
* Formal [#324](https://github.com/aabaa/mizar-evo-formal/pull/324)
  trial 16 checked paired relation tests with `paired_cut`, `lib_grid`
  and `ec_image`. The nested read and finite bridge stopped at intake,
  shape and totality were unproved, and functionality and image equality
  had hand arguments. [#334](https://github.com/aabaa/mizar-evo-formal/pull/334)
  uses guards for product correspondence. MML [#65](https://github.com/aabaa/mizar-evo-mml/pull/65)
  tests rectangle image and preimage by factor edges. None supplies this
  construction of three graphs and two split equations.
* The #92 run 010 module matches the checkout byte for byte. Its explicit
  self-map row condition is the expansion of the Cartesian square bound
  here by `SubsetDef` and `CartesianProductDef`. Its two legs already
  have rectangle bounds. Paths traverse the first graph then the second.
  Only the public definitions of `.relations` and `.subset` are imported.
  No #96, private import, previous theorem or general product theorem
  is needed. All prior STOPs stand.

## Saved comparison

| Item | SHA-256 |
| --- | --- |
| Public statement fixed before verification | `eaf9d576215ab5eb4f83620feb704c338f2d1d5c89c3529cb33155b31cc2f061` |
| Proof plan fixed before verification | `7de8e3f3ad174a7430354ccd77b4080acd04209af795d858789bc0ff1d568701` |
| Complete verified module | `f73b833b77be68fd91ab2a9ab0040401daa2db4a1f2de8602c9223a6a6488c01` |
| Saved comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

Saved provenance identifies processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
Each fresh package contained only the two manifests, lock, lib.rs,
the two definition modules and the complete new module. Both used CPU 9,
55 CPU seconds, a 59 second timeout and a 2 GiB address-space ceiling.

```sh
cargo metadata --locked --offline --format-version 1
cargo-mizar-fixed mizar verify --locked --offline --message-format json
```

A runner check initially overlooked the trailing newline and was fixed
before either command ran. Metadata found only local dependency-free Base
in both attempts. Attempt 1 returned `kernel.theorem.unproved` without a
location. The sole repair [decodes the guarded row](src/product_splitting.miz#L203)
before using the bounds, keeping the constructor expansion separate from
the propositional step. Attempt 2 exited 0 with success and no diagnostics.
Verification stopped there. No slicing, diagnostic runs or old inputs.

A separate read-only review reconstructed the public formula, checked
witness terms, parent, hashes, commands, full inputs and results, and
confirmed the single local edit. Finite controls enumerated 77,325
candidate retraction and section pairs on sizes 0 through 4. The 175
splittings gave 30,625 ordered pairs, including 349 with an empty factor.
All six projection squares, both equations, idempotence and image equality
held. Seven negative controls passed. These are supplemental checks.

Local Draft comparison only. No compilation, solver, new axiom, choice,
quotient, six-atom change, acceptance, pin, Kernel or TCB change.
