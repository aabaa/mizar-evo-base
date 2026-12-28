# Edges between differences of fixed pairs

[ImagePreimageFixedPoints](src/image_preimage_fixed_points.miz#L58-L73)
is an original Base comparison for R ⊆ X × Y. Call (S,T) a fixed pair
when both tests hold for every object.

    y ∈ T  ⇔  ∃ x ∈ S, (x,y) ∈ R
    x ∈ S  ⇔  x ∈ X ∧ ∀ y ((x,y) ∈ R ⇒ y ∈ T)

Write these as T = I(S) and S = U(T). Supply (A,I) and (U,B) with
A ⊆ X and B ⊆ Y. The first pair says A is closure-fixed with its
image I. The second says B is interior-fixed with its universal
preimage U. Each pair satisfies both descriptions.

**Every point of U ∖ A has an edge to B ∖ I, and every point of B ∖ I
has an incoming edge from U ∖ A.** No inclusion between the pairs
is required.

* [Outgoing](src/image_preimage_fixed_points.miz#L92-L138). Take x ∈ U ∖ A.
  It lies in X and its row stays in B. If no edge ends in B ∖ I, the row
  stays in I, forcing x ∈ A. In particular an empty row cannot occur here.
* [Incoming](src/image_preimage_fixed_points.miz#L141-L189). Take y ∈ B ∖ I.
  Any witness x ∈ U for y ∈ B lies outside A, since otherwise the same
  edge witnesses y ∈ I.

Thus the differences are empty together, giving
[U ⊆ A iff B ⊆ I](src/image_preimage_fixed_points.miz#L191-L268).
Exchanging the pairs gives A ⊆ U iff I ⊆ B. By
[extensionality](src/image_preimage_fixed_points.miz#L307-L345),
**I = B iff A = U**. This characterizes the mutually inverse
order correspondence on supplied fixed points. There is no general
existence, selection of witnesses, new axiom or theorem import.

## Distinctness and stops

Both scalar comparisons specialize [#42](image_preimage_adjunction.md)
at (U,I) and (A,B). They and their equality consequence receive no
separate credit. [#43](image_preimage_closure.md) compares mixed
composites. The new conclusion gives an incident edge at each point
of the differences. The proof uses neither prior theorem.

For example take R = {(a,b)}, A = I = ∅, U = X and B = Y.
Both order tests and the equality test agree in each case below.

| X | Y | Missing hypothesis | Failure |
| --- | --- | --- | --- |
| {a,d} | {b} | A = U(I) | d has no outgoing edge |
| {a} | {b,c} | B = I(U) | c has no incoming edge |

The [rectangle stop](restricted_universal_preimage.md#comparison-and-stop)
compares hits and universal tests on a restricted graph. The
[surjection](image_preimage.md), [saturation](saturated_subsets.md) and
[round-trip and reflection](equal_fiber_order.md) stops concern ordinary
preimages or two graphs. No restriction, function specialization, recovery,
unit, counit or idempotence comparison was run.

## Isolated comparison

Base parent `acd2332a370f35fb12957afc6a1b37b53cd903ac`.
The [#43 path](image_preimage_closure.md#isolated-comparison) used CPU 5,
55 CPU seconds, 59 wall seconds and 2 GiB address space. Each fresh
offline package contained the same six shared inputs and this candidate.
The statement was byte-identical and stderr was empty throughout.

| Attempt | Exit | Stdout bytes | Wall s | Peak RSS KiB |
| --- | ---: | ---: | ---: | ---: |
| Initial | 1 | 150 | 0.54 | 35652 |
| Correction 1 | 1 | 168 | 0.54 | 35644 |
| Correction 2 | 0 | 93 | 0.61 | 35644 |

After `kernel.theorem.unproved` the first correction separated the
order comparisons and grouped the edge claims. After the distinct
`subset.source.unsupported_or_inconsistent` the second used private
predicates for the quantified assumptions. Neither refusal named a step.

For carrier sizes 0–3 the finite check covered 689 relations and 37,477
input pairs. Of 9,670 fixed comparisons, 2,444 matched and 976 were
incomparable. With just one fixedness condition dropped, 1,246 inputs
per side retained both scalar orders and equality agreement but failed
the corresponding witness test.

Local raw evidence in `/tmp/base-fixedpoint.R4ZKzm8v/comparisons.tar.gz`
includes the pre-screen, inputs, commands, streams, identities, resource
logs, finite check and manifest. No formal admission or article credit.

```text
1c0c4fc722bd5a1cb3181e68f4be71a80e2edf44f4b0f0bfd226d26be838c2bf  statement
614e1bbf98fdf5eeea2d7af897b7715b29a8dd84a0914aceddf41c9adef25029  image_preimage_fixed_points.miz
d6c0717fc37f4e23c6ff834951ac7f0d051676d82a9626f339206479814dad52  comparisons.tar.gz
```
