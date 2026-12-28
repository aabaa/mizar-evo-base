# Which rows are forced by a relational image?

Let R ⊆ X × Y. Write R(x,y) for membership of the ordered pair.
All membership tests below range over **every object**. For A ⊆ X,
use the following notation for supplied sets.

    y ∈ I(A)  ⇔  ∃ u ∈ A, R(u,y)
    u ∈ U(T)  ⇔  u ∈ X ∧ ∀ y (R(u,y) ⇒ y ∈ T)
    I = I(A)     C = U(I)

Every B ⊆ X with image I lies in C by [adjunction](image_preimage_adjunction.md).
In particular A ⊆ C, so every y ∈ I has a witness in C. Conversely every
edge from C ends in I. Thus C itself generates I and is the largest
such source. For two supplied inputs with exact images and closures,

    I(A) = I(B)  ⇔  U(I(A)) = U(I(B)).

The forward direction substitutes equal images in the row test. For the
reverse, the common closure generates both images. This also puts both
pairs under [#44](image_preimage_fixed_points.md). The scalar equivalence
receives no separate comparison.

## Exact loss of endpoints

[ImageRowClass](src/image_row_class.miz#L79-L102) takes a supplied
E ⊆ X × X with E(u,v) iff u,v ∈ X and ∀ y (R(u,y) ⇔ R(v,y)).
For x ∈ X, write [x] for the predicate E(x,–). Supply D and J with
u ∈ D iff u ∈ C and ¬E(x,u), and J = I(D). Then

    y ∈ I ∖ J  ⇔  x ∈ C ∧ R(x,y) ∧ ∀ u ∈ C (R(u,y) ⇒ E(x,u)).

[Forward](src/image_row_class.miz#L197-L326), a witness in C outside
the class would put y in J. Take an A-witness for y. It lies in C, so
its row equals x's row. This transfers both the edge to y and the test
for membership in C. [Conversely](src/image_row_class.miz#L327-L381),
the edge from x puts y in I and the last condition excludes every
D-witness. In particular x ∈ C cannot be omitted. A row outside C
can have an endpoint with no witness in C, for example when A is empty.

This gives the precise test for whether **every** B ⊆ X with I(B) = I
meets [x]. It does iff some y lies in I ∖ J. Each such y requires a
[witness in B](src/image_row_class.miz#L383-L463), and
[B ⊆ C](src/image_row_class.miz#L126-L177) puts that witness in [x].
If nothing is lost, J ⊆ I since D ⊆ C, so
[D itself](src/image_row_class.miz#L465-L579) generates I and misses [x].

| Position of x | Can a generator meet [x]? | Can one miss it? |
| --- | --- | --- |
| Outside C | No, the row test is constant on [x] | Yes, A |
| In C, J = I | Yes, C | Yes, D |
| In C, J ≠ I | Yes, every generator | No |

An empty row is always optional. For rows a = {p,q}, b = {p}, c = {q},
both {a} and {b,c} generate {p,q} while meeting disjoint classes. With
c absent, q forces the class of a. If a second point has a's row, either
one can witness q. Removing just a would miss that constraint.

For u ∈ A and v ∈ B with the same image I, unequal rows are distinguished
exactly by an endpoint in I reached by just one of u and v. The other
source must reach it through a different point. For singleton sources
this is impossible, so equality of singleton images, equality of their
closures and E(u,v) coincide whenever those sets are supplied.

## Quotients and scope

For a supplied complete [family of E-classes](bounded_row_family.md),
C is a union of blocks. Meeting the same blocks suffices for equal
images by transferring witnesses along E. The example shows why the
converse fails. The two tests for equality of images and equality of
closures give the same equivalence on supplied sources. Hence a supplied
observation is constant on one set of fibers iff it is constant on the
other. This is the constancy condition for factorization. No quotient
family, projection or factor map is inferred. The
[factor existence stop](partition_constant_factorization.md#full-goal-that-remains-open)
stands.

Base #31–34 treat surjection fibers, saturation, partition and row
families and transversal lifts. [Same-fiber transfer](equal_fiber_order.md)
uses two functions. Here one arbitrary relation is fixed. #35–41 treat
paths, preimage operations, duality and restrictions. No graph changes
here. [#43](image_preimage_closure.md) and #44 compare composites and
fixed pairs. D need not be closed, as {b,c} above shows. [#45](image_preimage_families.md)
and [#46](image_preimage_distribution.md) compare supplied aggregates.
The test here quantifies over individual generators without collecting
them. No earlier theorem, stopped goal or unrestricted construction was run.

## Isolated comparison

Base parent `d08dfe09f9822a6ad26f4efc7daa46e74ddcbe54`. The #46
comparator `b909a5fa` ran offline on CPU 5 with 55 CPU seconds, 59 wall
seconds and 2 GiB address space. Each package contained the six unchanged
inputs and this module. Stderr was empty throughout.

| Attempt | Exit | Stdout bytes | Wall s | Peak RSS KiB |
| --- | ---: | ---: | ---: | ---: |
| Initial | 1 | 156 | 0.67 | 39704 |
| Correction 1 | 1 | 138 | 0.67 | 39580 |
| Correction 2 | 0 | 93 | 0.75 | 40432 |

After `subset.source.unsupported_or_inconsistent`, the first repair
grouped the quantified row assumption in a private predicate. After
`kernel.theorem.unproved`, the second specialized guarded implications
and folded the generator test. Neither diagnostic named a step.

For carrier sizes 0–3, enumeration covered 689 relations, 38,864 source
pairs and 14,750 class tests. Of these tests, 5,334 forced the class,
5,164 made it optional and 4,252 excluded it. Using A in place of C
misclassified 408 cases. Deleting only x misclassified 2,169.

Local raw evidence is in `/tmp/base-row-closure.PDqPgCqQ/comparisons.tar.gz`.
No admission, pin change or coverage credit.

```text
71f67bbbc20186d56043f005695d3c97c2d167bad91e72f9d3d768e39e0cf89d  statement
a843354e161be2cddfce5aae53ebd462f65a0c085ea923fdf289b400bc6bb2fe  image_row_class.miz
9842784ff486125474c8e7fcd69fc8f817a1034c7ad248735ccc24b59f906b9f  comparisons.tar.gz
```
