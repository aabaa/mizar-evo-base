# Relational image preserves joins and universal preimage preserves meets

[ImagePreimageDistribution](src/image_preimage_distribution.miz#L101-L132)
is an original Base comparison for one supplied R ⊆ X × Y. Each clause
has independent inputs. All membership tests apply to every object.

    y ∈ I(A)  ⇔  ∃ x ∈ A, (x,y) ∈ R
    x ∈ U(B)  ⇔  x ∈ X ∧ ∀ y ((x,y) ∈ R ⇒ y ∈ B)
    z ∈ ∨F    ⇔  ∃ A ∈ F, z ∈ A
    z ∈ ∧D G  ⇔  z ∈ D ∧ ∀ B ∈ G, z ∈ B

Each symbol denotes a supplied set with the indicated law. The subscript
carrier D in the last line determines the empty meet.

| Input family | Supplied partners | Supplied aggregates and conclusion |
| --- | --- | --- |
| Every member of F is a subset of X | Each A ∈ F has an image in H. For every w, w ∈ H iff w is an image of some A ∈ F. | S = ∨F, J = I(S), N = ∨H. Then J = N. |
| Every member of G is a subset of Y | Each B ∈ G has a universal preimage in K. For every w, w ∈ K iff w is a universal preimage of some B ∈ G. | T = ∧Y G, V = U(T), M = ∧X K. Then V = M. |

The partner clauses supply a witness for each input without constructing
a family or choosing representatives. Distinct inputs may share a partner.

## Proof and relation to the adjunction

In the [join proof](src/image_preimage_distribution.miz#L137-L330),
an edge from S starts in some A ∈ F. Its endpoint lies in A's supplied
image and hence in N. Conversely an endpoint in N belongs to a member
of H. Exact membership gives a source A ∈ F whose edge witnesses the
same endpoint from S.

In the [meet proof](src/image_preimage_distribution.miz#L332-L517),
a row inside T lies inside every target that accounts for a member of K.
Conversely, for each B ∈ G, use its supplied cut in K to put every
endpoint in B. The [product bound](src/image_preimage_distribution.miz#L448-L455)
puts each endpoint in Y even when G is empty. Thus ∧Y ∅ = Y and
U(Y) = ∧X ∅ = X. An empty source family gives two empty joins.
Empty rows pass every universal test inside X. Outside X the guard fails.

The [adjunction](image_preimage_adjunction.md) explains both directions
of preservation. With the indicated test sets and partners supplied,
the following chains compare upper and lower bounds.

    I(∨F) ⊆ B  ⇔  ∨F ⊆ U(B)  ⇔  ∀ A ∈ F, I(A) ⊆ B  ⇔  ∨H ⊆ B
    A ⊆ U(∧Y G)  ⇔  I(A) ⊆ ∧Y G  ⇔  ∀ B ∈ G, A ⊆ U(B)  ⇔  A ⊆ ∧X K

Here A ⊆ X and B ⊆ Y. The proof uses membership directly, so it
requires no additional test partners or previous comparison as a theorem.

## Scope and evidence

The historical binary image law assumes a surjection.
[Existential preimage union](bounded_preimage_operations.md) and
[universal preimage intersection](bounded_universal_preimage_algebra.md)
use two operands. The #37–41 screen also covered bounded constructions,
row coverage, function families, diagonal, duality, composition and
restriction. No graph changes here. [#43](image_preimage_closure.md)
and [#44](image_preimage_fixed_points.md) concern scalar operations or
fixed pairs. [#45](image_preimage_families.md) meets fixed sources and
joins fixed targets. Here even nonfixed inputs qualify. For R empty
and both carriers inhabited, ∅ on X and Y on Y are such examples.

EU intersects varying equivalence graphs. The general set-family
intersection and greatest lower bound task stays excluded. No standalone
ET statement was identifiable in the local inventories. No family
formation, general union existence or stopped comparison was run.

Base parent `c18dae2822df4eb78ec54f5c63b82cf5cd954878`. Two fresh
offline packages each contained the six unchanged shared files from
[#45](image_preimage_families.md) and this module. Same comparator
`b909a5fa`, CPU 6, 55 CPU seconds, 59 wall seconds, 2 GiB address space.

| Attempt | Exit | Stdout / stderr bytes | Wall s | Peak RSS KiB |
| --- | ---: | ---: | ---: | ---: |
| Initial | 1 | 150 / 0 | 0.66 | 37220 |
| Correction 1 | 0 | 93 / 0 | 0.70 | 37440 |

The initial `kernel.theorem.unproved` identified no step. The correction
used the member fact directly with the supply law at
[191](src/image_preimage_distribution.miz#L191) and
[460](src/image_preimage_distribution.miz#L460). The statement stayed
byte-identical.

An independent finite check covered 689 graphs with carrier sizes 0–3
and 151,188 input families per law. Each side included 689 empty families
and 114,016 cases with coinciding partners. For sizes 0–2 it also checked
4,724 input/output family pairs per law, including inexact outputs.

Raw packages, commands, streams, checksums, limits, screen and finite
check are in `/tmp/base-preservation.33VzRF6u/comparisons.tar.gz`.
Isolated comparison only. No admission, pin change or formal credit.

```text
e5fc141c2a76b16d3a8afa3513e7294808fa86a4e9cc712e8529c39fa8728371  statement
2219163a6e58ab6f0f18e323222c2a13f493ceeefa1c764289898e28a64c6910  image_preimage_distribution.miz
325c743fa0f13964f8d63ee503973cd1cd2fd22e4a042a6025508da919048167  comparisons.tar.gz
```
