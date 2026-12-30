# Pointwise order and commuting closures

[ClosureOrderAndComposition](src/idempotent_self_map_splitting.miz#L1395)
is an original Base comparison result on [#93](https://github.com/aabaa/mizar-evo-base/pull/93)
at `58f62c2afb9961caf9eb06aa8b61267491c0f2b4`. The first 1,323 lines
of the module are unchanged.

The graphs C and E represent c and d on the same poset (D,R). Each
graph has only pairs from D × D, is total and single-valued, has a loop
at each output, and is extensive and monotone. These are the expanded
premises of #93. The witnesses F and G are the existing fixed cuts of
C and E in D. The empty carrier is allowed.

## Comparison without commutation

For closures on D the following four conditions are equivalent.

| Condition | Graph interpretation |
| --- | --- |
| c ≤ d | At each x, the outputs u of C and v of E satisfy u R v. |
| Fix(d) ⊆ Fix(c) | G ⊆ F. |
| c ∘ d = d | Each E output v has a C loop. |
| d ∘ c = d | For the same u and v, (u,v) belongs to E. |

[Reverse](src/idempotent_self_map_splitting.miz#L1573) uses
y ≤ c(y) ≤ d(y) = y at a fixed point of d. Conversely,
[CompareCuts](src/idempotent_self_map_splitting.miz#L1646) uses d(x)
as a c-fixed competitor above x. This also gives the
[output law](src/idempotent_self_map_splitting.miz#L1712).
For the [input law](src/idempotent_self_map_splitting.miz#L1761),
apply d to x ≤ c(x) ≤ d(x). Both outer values are d(x). Conversely,
d(c(x)) = d(x) and extensivity give c(x) ≤ d(x).

[Equal fixed cuts](src/idempotent_self_map_splitting.miz#L1986)
give both pointwise inequalities. Antisymmetry identifies outputs.
[Contain](src/idempotent_self_map_splitting.miz#L1895) uses the row
premise to extend the argument to every graph member, giving C = E.

## Two leastness statements

The composite uses paths x → d(x) → c(d(x)). The theorem proves
[totality](src/idempotent_self_map_splitting.miz#L2056) directly for
these paths. It uses no supplied composite and introduces no composite
set constructor. [#91](https://github.com/aabaa/mizar-evo-base/pull/91)
handles the separate construction of a graph set.

1. [Minimal](src/idempotent_self_map_splitting.miz#L2185) compares the
   two steps successively with any common fixed y ≥ x. Commutation
   lets [Common](src/idempotent_self_map_splitting.miz#L2241) read the
   same endpoint with either map last. Thus the endpoint is itself
   common fixed and above x, so it is the least such y. The
   [loop criterion](src/idempotent_self_map_splitting.miz#L2303)
   gives exactly F ∩ G and hence idempotence. A larger input supplies
   another competitor, giving monotonicity. At equal inputs this gives
   uniqueness by antisymmetry.
2. The composite dominates both maps since each endpoint is a fixed
   competitor for both. [LeastUpper](src/idempotent_self_map_splitting.miz#L2446)
   takes any upper closure H with the same graph premises. Reverse
   inclusion puts H(x) in F ∩ G, so the composite is pointwise below H.
   This proves the join among closures on D.

For example, on 0 < 1 < 2 take c = (0,2,2) and d = (1,1,2), listing
outputs in order. Then d(c(0)) = 1 is not c-fixed, while c(d(0)) = 2.
Commutation matters for the common endpoint.

## Comparison evidence

| Input | SHA-256 |
| --- | --- |
| #93 module | `6cca91345dacf6b5b8ff6996d7b8383c3b5d7efa68c1512bcf063f391b207e8f` |
| Verified module | `4ecb1903dc6b8dde085141371cc0a17dfe30158f9f8742e057ca58357e0e03cd` |
| Fixed comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

The saved comparator record identifies processor revision
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. Each isolated input had
only the two manifests, lockfile, lib.rs, relations.miz, subset.miz and
this module. The six-atom limit stayed unchanged.

```sh
cargo metadata --locked --offline --format-version 1
cargo-mizar-fixed mizar verify --locked --offline --message-format json
```

Only **012** verifies the complete result. Both commands exited 0 with
empty stderr. Run 001 reported unsupported or inconsistent source.
Checks 002–011 omitted the earlier theorems and isolated parts of this
group. They include an incomplete scratch extraction in 008. The
corrections name the path equivalence, separate the graph and subset
facts, and specialize mutual inclusion for equal sets. The public
formula is byte-identical across both full inputs.

The independent saved audit checks the inputs, formula, witnesses,
correction and raw command results without another verifier run.
Separate finite controls covered all 243 labeled posets of sizes 0–4,
1,014 closures and 5,946 ordered pairs. For 5,046 commuting pairs they
checked 19,999 pointwise minima and 9,867 comparisons against upper
closures. In 510 cases the join differed from both inputs.

Comparison only. No standalone replay of earlier theorems, adjoint
branch, new axiom, choice, compilation, external solver or change to
admission, pins, Kernel or TCB.
