# Relational image and universal preimage

[ImagePreimageAdjunction](src/image_preimage_adjunction.miz#L31-L39)
is an original Base comparison. Let R ⊆ X × Y, A ⊆ X and B ⊆ Y.
Supply sets I and U satisfying these laws for every object.

    y ∈ I  ⇔  ∃ x ∈ A, (x,y) ∈ R
    x ∈ U  ⇔  x ∈ X ∧ ∀ y ((x,y) ∈ R ⇒ y ∈ B)

Then **I ⊆ B iff A ⊆ U**. Both inclusions say that every edge
starting in A ends in B. [Forward](src/image_preimage_adjunction.miz#L63-L116),
A ⊆ X supplies the source guard and each edge supplies its own witness
for I. [In reverse](src/image_preimage_adjunction.miz#L119-L173), the
witness for y ∈ I belongs to U, so its row test applies to that edge.
The carrier bounds on R and B specify the setting. The argument uses
no construction of I or U, totality, functionality or choice.

## Prior statements and stops

The earlier Base `RestrictionImage` gives the image test via a restricted
range. [BoundedUniversalPreimage](bounded_universal_preimage.md) gives
the guarded row test. [Duality](bounded_preimage_duality.md) tests a
complementary hit. [Composition](bounded_universal_preimage_algebra.md)
and [#41](restricted_universal_preimage.md) change the graph. The
rectangle STOP compares two kinds of row on a restricted graph.
The [surjection STOP](image_preimage.md#isolated-comparisons) asks for
target recovery and an intersection identity.

On total functions the equivalence specializes to FUNCT_2 T95. That
specialization remains excluded along with the EQREL_1 T46 STOP and
withheld FUNCT_1 T113. Their hit-to-image implication requires a
different step. Take A = X = {a}, B = {b}, Y = {b,c} with b ≠ c.
If a reaches both values, it hits B but fails the universal test,
and both inclusions are false. With no edges it has no hit and both
inclusions are true. No inference from one hit to all outputs enters
the proof. Applying the same law to a supplied converse just exchanges
coordinates, so no inverse variant was run.

## Isolated comparison

Base parent `b0777bd0de24597c16aad5377696bc6fb7a5f199`. The
[#41 path](restricted_universal_preimage.md#comparison-and-stop) used
CPU 6 here, with 55 CPU seconds, 59 wall seconds and 2 GiB address space.
Each fresh offline package contained six unchanged inputs and one candidate.
The initial `kernel.theorem.unproved` identified no step. The correction
named the image witness predicate and specialized both membership laws
and inclusion implications at the relevant objects. The statement stayed
byte-identical. Both stderr streams were empty.

| Attempt | Exit | Stdout bytes | Wall s | Peak RSS KiB |
| --- | ---: | ---: | ---: | ---: |
| Initial | 1 | 148 | 0.40 | 35652 |
| Correction 1 | 0 | 93 | 0.48 | 35652 |

For carrier sizes 0–2, the finite check included stray members among
candidate sets. Of 279,620 pairs, 341 met both exact laws. Both inclusions
held in 231 cases and both failed in 110. Replacing U by the existential
preimage broke the forward implication in 68 cases and the reverse in 24.

Local raw evidence in `/tmp/base-adjunction.cAYWVj89/comparisons.tar.gz`
includes the prior screen, both packages, commands, identities, streams,
resource logs, finite check and manifest. No full run, admission, independent
certification or coverage credit.

```text
b185ef7b37e3ad28e6e4f5898c4f353d339a4f843477d10b00ca354296adfc22  statement
1ae7e642636602dde9133706c97e0c36f48c28b634f93c7172cdf37be085dbe3  image_preimage_adjunction.miz
06d01fefdd9b3d1745564b1722dffcc36645ec89b5cbbe65e307fb2939a18bb7  comparisons.tar.gz
```
