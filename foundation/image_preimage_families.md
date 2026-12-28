# Supplied families of relational fixed points

[ImagePreimageFamilies](src/image_preimage_families.miz#L83-L111)
is an original Base comparison for one relation R ⊆ X × Y. All tests
below range over **every object**, including points outside the carriers.

    y ∈ I(A)  ⇔  ∃ x ∈ A, (x,y) ∈ R
    x ∈ U(B)  ⇔  x ∈ X ∧ ∀ y ((x,y) ∈ R ⇒ y ∈ B)

A fixed pair (A,B) satisfies both tests with I(A) = B and U(B) = A.
In each clause D is an arbitrary supplied pool. Family membership is exact.

* w ∈ F iff w ∈ D and w = A for some fixed pair (A,I).
* w ∈ G iff w ∈ D and w = B for some fixed pair (U,B).

Taking D equal to the family permits any supplied family of fixed
members with such witnesses. There is no requirement to collect their
partners or to supply all fixed sets. Each clause has its own inputs.

| Supplied aggregate | Supplied steps | Conclusion |
| --- | --- | --- |
| x ∈ M ⇔ x ∈ X and ∀ A ∈ F, x ∈ A | J = I(M), C = U(J) | C = M |
| y ∈ N ⇔ ∃ B ∈ G, y ∈ B | V = U(N), O = I(V) | O = N |

## Proof and use

For the [intersection](src/image_preimage_families.miz#L217-L355),
fix A ∈ F. Each witness from M also belongs to A, so J ⊆ I(A).
Each row passing the test for J therefore passes the test for I(A).
Hence C ⊆ A. The guard gives C ⊆ X, so C ⊆ M even when F is empty.
Conversely each x ∈ M witnesses every one of its endpoints in J.

For the [union](src/image_preimage_families.miz#L357-L508), fix B ∈ G.
A row contained in B stays inside N. Each image witness for B thus
belongs to V, giving B ⊆ O and N ⊆ O. Every endpoint witnessed from V
already belongs to N. Empty families give M = X and N = ∅.

**Minimality in the pool.** If M ∈ D, the pair (M,J) now meets both
tests, so the reverse family implication puts M in F. Thus M is the
least member of F. In particular, for a pool of candidate supersets of
a seed, this gives its least closure-fixed extension in the pool whenever
the intersection stays in the pool. Dually N ∈ D makes N the greatest
member of G. The pool condition matters. For the identity on {a,b}
take D = {{a},{b}}. Both members are fixed but neither aggregate is in D.

## Scope and evidence

[#42](image_preimage_adjunction.md) compares inclusions,
[#43](image_preimage_closure.md) gives scalar order, bounds and stability,
and [#44](image_preimage_fixed_points.md) compares edges between two fixed
pairs. The family laws follow by applying order and bounds memberwise.
The proof derives the needed steps locally from membership. It imports
only relations and subset. No separate scalar result or credit.

The EU stop intersects varying equivalence graphs. Here R stays fixed
and the families need no [partition](partition_correspondence.md),
[row coverage](bounded_row_family.md) or [fiber](saturated_subsets.md)
conditions. No set-family construction, unrestricted union, graph
intersection or stopped comparison was attempted. The screened local
inventories had no matching statement or separately identifiable ET entry.

Base parent `375f2262c3fb24d331d12f14c670b527dbdfa17f`. The
[#44 comparator](image_preimage_fixed_points.md#isolated-comparison)
ran on CPU 4 with limits of 55 CPU seconds, 59 wall seconds and 2 GiB
address space. Each fresh offline package had six unchanged shared files
and this candidate. Both stderr streams were empty.

| Attempt | Exit | Stdout bytes | Wall s | Peak RSS KiB |
| --- | ---: | ---: | ---: | ---: |
| Initial | 1 | 146 | 0.59 | 35660 |
| Correction 1 | 0 | 93 | 0.68 | 37444 |

The initial `kernel.theorem.unproved` named no step. The correction
separated quantified membership tests and specialized implications.
A local singleton guard names each supplied partner as in the
[composition proof](src/universal_composite_preimage.miz#L159-L168).
It reduces to self-equality. The public statement stayed byte-identical.

For carrier sizes 0–3 the finite check covered 689 relations and
151,188 pools per side, including 12,196 per side containing only fixed
members. On each side the aggregate lay outside the pool 26,677 times.
Aggregating the entire pool without filtering failed fixedness 60,340
times per side.

Local raw evidence in `/tmp/base-fixed-family.V61Dvl3Z/comparisons.tar.gz`
includes both packages, pre-screen, commands, identities, streams, limits,
resource logs, finite check and manifest. Isolated comparison only.
No formal admission, pin change or article credit.

```text
32beb056eeb632646aad5ec5aff5580f3ae86c288fe178510bb1a81d142767f6  statement
229bdd558f15ac7340293413a7d03ec40427b569dbba9841c14d073847385d9d  image_preimage_families.miz
0fb9621a3da3a9b36f816ccf3280c169879416de6e9814396005923add29dde4  comparisons.tar.gz
```
