# Supplied bounds for the fixed points of a closure operator

[ClosureFixedBounds](src/idempotent_self_map_splitting.miz#L3473) is an
original Base result on local Draft #90 at
`57450459fc8ba44c3e7c044b5e119d836e2c13de`. It shares the module's
private graph definitions. The first 747 lines are unchanged.

## Hypotheses and witnesses

The theorem takes a poset with carrier D and order R contained in D × D.
It spells out reflexivity, transitivity and antisymmetry. Every member of
C is an ordered pair in D × D. Every x in D has exactly one output u,
so an edge (x,u) of C means u = c(x). The loop (u,u) at every output
expresses idempotence. The last two premises give extensivity and
monotonicity.

The witness F is `fixed_cut(D,C)`. For each A ⊆ D the proof gives
I = `graph_range(set_intersection(C,cartesian_product(A,D)))`.
[Exact](src/idempotent_self_map_splitting.miz#L3655) proves both
directions of membership in I = c[A]. Only the input is restricted to
A. Both outputs and fixed competitors use the original order R.

## Argument

1. [Least fixed point above x](src/idempotent_self_map_splitting.miz#L3595).
   The output u is fixed and x ≤ u. For fixed y with x ≤ y,
   monotonicity gives u ≤ c(y) = y. This proves leastness.
2. [Supremum](src/idempotent_self_map_splitting.miz#L3814).
   Given s = sup in D of A, monotonicity places c(s) above every
   member of I. If y in F bounds I above, each a in A satisfies
   a ≤ c(a) ≤ y by [totality and extensivity](src/idempotent_self_map_splitting.miz#L3745).
   Thus s ≤ y, so c(s) ≤ y by the first result. This is the supremum
   in F of I.
3. [Infimum](src/idempotent_self_map_splitting.miz#L3911).
   For B ⊆ F and m = inf in D of B, the first result gives c(m) ≤ b
   for each b in B. Hence c(m) ≤ m by greatestness. Extensivity and
   antisymmetry force m = c(m), so m belongs to F.

Neither family needs an element. For empty A the supremum premise
requires a bottom of D and gives its closure as the bottom of F.
For empty B the infimum premise requires a top of D and proves it
fixed. There is no completeness assumption or assertion of existence
of these ambient bounds.

The distinction between carriers matters. Let a and b be incomparable,
both below s, with s below t. Fix a, b and t and send s to t. For
A = {a,b}, the image is A itself. Its supremum in D is s, while its
supremum in F is t. This same order lacks a bottom.

## Saved comparison

This record applies only to [#93](https://github.com/aabaa/mizar-evo-base/commit/58f62c2afb9961caf9eb06aa8b61267491c0f2b4).
The source links above point to the joined draft, which has had static review only.

| Input | SHA-256 |
| --- | --- |
| Draft parent module | `d653198c2e3de4eb1b7769adc2f896032b117b06bb514d559e3f8dbbcd28ab48` |
| Verified module (#93 only) | `6cca91345dacf6b5b8ff6996d7b8383c3b5d7efa68c1512bcf063f391b207e8f` |
| Saved comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

The processor revision `b909a5faba5cb31877c17e0d6f6359db3972eb55`
comes from the saved comparator record. Native libraries resolved and
CLI help matched the saved reference. The scratch workspace contained
the two manifests, lockfile, lib.rs, relations.miz, subset.miz and the
proof module. Each attempt used fresh directories on CPU 10 with a
55 CPU second limit, a 59 second timeout and a 2 GiB address-space limit.

```sh
cargo metadata --locked --offline --format-version 1
cargo-mizar-fixed mizar verify --locked --offline --message-format json
```

The first group run reported an unproved theorem. Four scoped checks
omitted the parent theorem and isolated the upper-bound argument.
The correction separates membership in I from applying the upper
bound to that member. The public formula stayed byte-identical.
Only run 006 supports the complete result. Both commands exited 0
with empty stderr. Metadata listed only local base 0.1.0.

The saved review checks the inputs, formula, witnesses, correction and
raw results without replaying verification. Separate finite checks
enumerated all 243 labeled posets of sizes 0 through 4 and 1,014
closure operators across them. They checked 3,987 point values,
12,509 supplied suprema and 6,180 supplied infima. In 170 cases the
ambient supremum of the image differed from its supremum in F.

This local Draft is comparison evidence only. The six-atom rule was
unchanged. No new set constructor, unrestricted powerset, choice,
quotient, compilation, external solver or standalone replay of previous
results was used. There is no change to admission, pins, Kernel or TCB.
