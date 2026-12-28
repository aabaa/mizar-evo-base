# Universal preimages after source restriction

[RestrictedUniversalPreimage](src/restricted_universal_preimage.miz#L25-L37)
passed isolated comparison. Let R ⊆ X × Y, S ⊆ Y and A be any set.
Supply H with the exact law p ∈ H ⇔ p ∈ R ∧ p ∈ A × Y for **every**
object p. This also excludes nonpairs. By the bound on R this is the
[source restriction](README.md#elementary-relations) even if A extends beyond X.

Write U(Z,G,S) for the [existing cut](bounded_universal_preimage.md)
of x ∈ Z whose every G-successor belongs to S. The theorem constructs
all three cuts with their source bounds and exact membership tests.

| Source for H | Universal preimage |
| --- | --- |
| Keep X | U(X,H,S) = (X ∖ A) ∪ U(X,R,S) |
| Reduce to X ∩ A | U(X ∩ A,H,S) = A ∩ U(X,R,S) |

[On A](src/restricted_universal_preimage.miz#L62-L157), the product bound
keeps every R-edge. Off A, H has no edges. Thus a deleted row in X
that previously failed now passes with source X and disappears with
source X ∩ A. An empty retained row passes both tests even for S = ∅.
Neither cut admits an object outside X.

The [two conclusions](src/restricted_universal_preimage.miz#L158-L203)
share one row calculation. The reduced result also follows by
intersecting the ambient result with A. FUNCT_1 T70 filters existential
hits. With [duality](bounded_preimage_duality.md) it gives another route
to the ambient result. The [earlier universal algebra](bounded_universal_preimage_algebra.md)
treats target operations and supplied paths. No hit law, complement
duality or graph existence is counted here.

## Comparison and stop

Base parent `9e7fea0a746baaa51b5b236abc4ca031d3577266`. The
[#617 comparator and limits](bounded_universal_preimage_algebra.md#isolated-comparisons)
were unchanged except for CPU 5. Each call used a fresh offline package
with the six unchanged shared inputs and one candidate. Each correction
kept the public statement byte-identical. All stderr streams were empty.

| Branch | Exits | Wall seconds | Peak RSS KiB |
| --- | --- | --- | --- |
| Source | 1 → 0 | 0.45 → 0.52 | 35456 → 35460 |
| Rectangle, STOP | 1 → 1 | 0.65 → 0.70 | 37892 → 40968 |

Every failure reported `kernel.theorem.unproved` without a step.
The source correction separated product membership, retained and
deleted rows, and the two membership calculations. A finite check of
both source laws covered 682 cases with carrier sizes 0–2 and an
optional point outside X in A.

**STOP, no retest.** For H = R ∩ (A × C), the separate candidate
compared U(X,H,S) and the existential preimage of the same S under H.
It proposed that universal-only rows are X ∖ (A ∩ R⁻¹[C]) and
a row is existential-only iff its source belongs to A and it has
R-witnesses in both C ∩ S and C ∖ S. The diagnostic recurred after expanding
the source and difference arguments. Neither claim is accepted.
The stopped candidate stays outside the repository.

Local evidence in `/tmp/base-es-restriction.fI422pWm/comparisons.tar.gz`
includes the prior screen, exact inputs, commands, identities, streams,
resource records and manifest. Independent read-only review matched
the retained source to the successful input and checked the statements,
limits, hashes and stops without rerunning the comparisons. No admission,
pin or article credit.

```text
fe18b6c4525c60afb4366caf7e168d23b8b38337523dbc50c8e889fcde8d61c0  restricted_universal_preimage.miz
5548731aa00729629183239bcd021b870d6de9b19cef8a7426c11fa3e3f862c9  source statement
c45ab55d4993fa89e16786ac97c68edd36a101c8b2fc727b5e509c1edb0fb39d  stopped statement
d32c566023f805f037a71e29cebf897439ea0c4556a4a2b9606f0a3259b215a1  comparisons.tar.gz
```
