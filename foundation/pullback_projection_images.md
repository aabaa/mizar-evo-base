# B33 · Images of the pullback projections

[PullbackProjectionImages](src/pullback_projection_images.miz#L142-L170)
passed its first and only isolated comparison. This original Base draft
addresses [Formal #39, B33](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8219723918).
It carries no admission or coverage credit.

## Statement

Supply total maps f from A to C and g from B to C. Each graph lies
in the full product of its source and target, has an output at every
source element and is single-valued. These are the only hypotheses.

Construct P = { (a,b) ∈ A × B ∣ f(a) = g(b) } and its two total
coordinate maps L from P to A and R from P to B. Write I = f[A] and
J = g[B].

| Projection | Image | Onto exactly when |
| --- | --- | --- |
| L | f⁻¹[J] | I ⊆ J |
| R | g⁻¹[I] | J ⊆ I |

**Both projections are onto exactly when I = J. The pullback is empty
exactly when I and J are disjoint.** If A is empty and B is inhabited,
only L is onto. If both are empty, both projections are onto and P is
empty. Equal proper images suffice, even when neither map covers C.

## Argument

1. [Separate P](src/pullback_projection_images.miz#L283-L306) inside
   A × B by equality of the two output rows. Each row there is a
   singleton. [Cut L and R](src/pullback_projection_images.miz#L310-L566)
   inside P × A and P × B. The bounds rule out extra nonpair entries.
   The two paths from P to C [agree](src/pullback_projection_images.miz#L570-L689).
2. Fix an edge f(a) = c. If L reaches a, follow the other path from
   the same point of P to see that c belongs to J. Conversely, if
   c belongs to J, any witness b with g(b) = c gives equal rows.
   [The pair (a,b)](src/pullback_projection_images.miz#L1318-L1377)
   witnesses both projection values. This proves the
   [edge test](src/pullback_projection_images.miz#L754-L843) without
   choosing a section. Exchanging the paths gives the second test.
3. [Apply totality and the graph bounds](src/pullback_projection_images.miz#L846-L1050).
   For every object x, L reaches x iff some c in J satisfies f(x) = c.
   Outside A both sides are false. The analogous test for R uses I.
   Covering all of A therefore means every attained f-value belongs
   to J, and covering B means the reverse inclusion. Mutual inclusion
   gives [equality](src/pullback_projection_images.miz#L1052-L1092).
4. [A point of P gives a common value](src/pullback_projection_images.miz#L1095-L1266)
   by following L and f. Conversely a common value has an f-preimage
   reached by L by the edge test, hence P has a point.

## Independence and comparison record

The proof imports only `.relations` and `.subset`. It includes
[the concrete #108 construction](https://github.com/aabaa/mizar-evo-base/blob/5cea760739d13e7f0a599cde817012c3f916dc21/foundation/src/bounded_pullback.miz#L310-L718)
and the [single-valued row argument](https://github.com/aabaa/mizar-evo-base/blob/3b4ebc4a9cee9308ed48dfa3010f9e4eca08564b/foundation/src/image_fiber_comparison.miz#L446-L490)
locally. The source of each matched its successful individual input.
[Result](src/pullback_projection_images.miz#L1519) supplies all three
witnesses. There is no assumed square, prior theorem import, section,
choice principle or dependency on combined acceptance.

The screen covered 274 saved attempts in 31 series and 291 reachable
Foundation source and note revisions. No equivalent target was found.
B19 constructs a section under an extra hypothesis and separately
tests injectivity. B23 and B29 compare inputs of a single map.
The six specified STOPs remain closed.

| Prior case | Distinct target |
| --- | --- |
| B20 | Pasting universal squares |
| B25 | A unique diagonal filler in a commuting square |
| B26 | Product coordinate isomorphisms and naturality |
| B27 | Converse composites and diagonal criteria for general relations |
| B31, stopped before comparison | Fixed images and inverse restrictions from a three-map identity |
| B32 | Equalizers of parallel maps under precomposition and postcomposition |

| Frozen item | Identity |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Public statement SHA-256 | `db13a9a0efbcc6ea5a9a73d65b00b3cd81c9604bd18446e2932790f55d15c447` |
| Module SHA-256 | `9c69a21166e41568db0c0bceb24e7c4f2ba94b591f2482929a38698dd13d5830` |

Run 001 used the unchanged six-atom limit. Cargo metadata and verification
both ran locked and offline, exited 0 and wrote no stderr. Metadata
listed only local dependency-free Base 0.1.0. The verifier returned a
single success record. A separate read-only audit reconstructed the
typed statement and checked the commands, original result and all
seven input hashes before and after. No replay, pin, Kernel/TCB or
HOLD change.

Supplemental finite checks enumerated 131,909 map pairs on tagged
carriers of sizes 0 through 4. They covered all eight combinations of
the two coverage flags and inhabitation of P, including 7,208 cases
of disjoint nonempty images. These checks give no proof credit.
