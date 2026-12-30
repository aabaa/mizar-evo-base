# Comparing generating families for one closure

**Draft · STOP.** Both comparison inputs returned `kernel.theorem.unproved`.
There is no verified new theorem. The [candidate](comparison/closure_generator_order.miz.append)
is the exact suffix of input 002, kept outside the package sources.
[Base #93](https://github.com/aabaa/mizar-evo-base/pull/93) remains unchanged.
This is original Base work for [Formal #39, group 3](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8211477151).
[Base #95](https://github.com/aabaa/mizar-evo-base/pull/95) compares two
operators. Here only the generating families vary.

## Statement and mathematical proof

Use #93's partial order R on D and closure graph C. The order is contained
in D × D, reflexive, transitive and antisymmetric. C consists of pairs in
D × D, has exactly one output for each input in D, is extensive and
monotone, and has a loop at each output.

Supply A, B ⊆ D and their **ambient** suprema s, t. In particular, s ∈ D,
every a ∈ A satisfies a ≤ s, and s ≤ y for every y ∈ D that bounds all
of A above. Require the same three facts for t and B. Write u = c(s)
and v = c(t), witnessed by (s,u), (t,v) ∈ C.

* **Comparison.** The outputs u, v belong to D and are fixed. Each
  a ∈ A satisfies a ≤ s ≤ u, and each b ∈ B satisfies b ≤ t ≤ v.
  If u ≤ v, then v bounds A. Conversely, if v bounds A, use v as the
  competitor in the leastness of s. This gives s ≤ v, hence
  u = c(s) ≤ c(v) = v.
* **Mutual bounds.** If v bounds A and u bounds B, use u as the
  competitor for t as well. Then v ≤ u, so antisymmetry gives u = v.
* **Replacement.** Suppose B = c[A] exactly. For a ∈ A, totality
  supplies c(a) ∈ B, so a ≤ c(a) ≤ v. Each b ∈ B has a witness a ∈ A
  with b = c(a) ≤ c(s) = u by monotonicity. Apply mutual bounds.
  The result is c(sup c[A]) = c(s). The supplied sup c[A] can itself
  fail to be fixed.
* **Redundancy.** Suppose z ∈ D, z ≤ u and B = A ∪ {z} exactly.
  Then v bounds A by inclusion. Every b ∈ B is either in A or equal
  to z, so u bounds B. Mutual bounds apply even when z exceeds s or
  already belongs to A.

These arguments also cover empty families whenever their suprema are
supplied. An empty family requires a bottom. No family of all subsets or
completeness assumption is needed.

### Why the second supremum matters

Take eight elements a, b, x, y, s, p, q, h. Generate the order by
a < x, b < y, a < s, b < s, each of x, y, s below both p and q,
and p, q below h. Send a to x, b to y, fix x and y, and send s, p, q, h
to h. This is a closure. For A = {a,b} we have sup A = s and c(s) = h.
Both c[A] = {x,y} and A ∪ {x} have incomparable minimal upper bounds
p and q. Neither has a supremum in D, even though x ≤ c(s).

## Saved comparison record

Parent `58f62c2afb9961caf9eb06aa8b61267491c0f2b4` supplies the first
1,323 lines of both inputs. The saved executable for processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` matched SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.

| Module | SHA-256 |
| --- | --- |
| #93 | `6cca91345dacf6b5b8ff6996d7b8383c3b5d7efa68c1512bcf063f391b207e8f` |
| 001 | `f51e7caabcffbaf1c56f269028aa3d5384f671b7f5d435e43c6dac0f2ab95a18` |
| 002 | `3618e5be34e642e913c95d40086bd2dad070bade7a968ea9ecdb5f31b8864893` |

Each isolated workspace contained the two manifests, lockfile, lib.rs,
relations.miz, subset.miz and the augmented proof module. Both commands
used a fresh offline environment for each input.

```sh
cargo metadata --locked --offline --format-version 1
cargo-mizar-fixed mizar verify --locked --offline --message-format json
```

Metadata exited 0 for local base 0.1.0 alone. Both verification runs
exited 1 with empty stderr and the same JSON error
`base: idempotent_self_map_splitting: kernel.theorem.unproved`.
Input 002 isolated the expansion of the adjoined family's membership law
in a separate proof step. The public formula stayed byte-identical.
The diagnostic gives no failing step. Verification stopped there.
No old result ran separately. The six-atom limit, admission, pins,
signatures, Kernel and TCB are unchanged.

The independent saved audit checks both inputs and raw results without
replaying verification. Separate enumeration of all 243 labeled posets
of sizes 0 through 4 and their 1,014 closures checked 170,153 ordered
family pairs with supplied suprema, including 10,504 with an empty side.
The ambient supremum changed in 2,048 of 12,509 image cases and 3,538
of 40,403 redundant additions. The closed value was unchanged in each.
These finite checks carry no formal verification credit.
