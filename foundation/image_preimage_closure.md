# Closure and interior for a supplied relation

[ImagePreimageClosure](src/image_preimage_closure.miz#L31-L68) groups two
order and idempotence laws for the same R ⊆ X × Y. For A ⊆ X and B ⊆ Y,
the notation below refers only to supplied sets. At **each** step the
membership test holds for every object.

    y ∈ I(A)  ⇔  ∃ x ∈ A, (x,y) ∈ R
    x ∈ U(B)  ⇔  x ∈ X ∧ ∀ y ((x,y) ∈ R ⇒ y ∈ B)

| Operation | Bound | Order | Second application |
| --- | --- | --- | --- |
| C(A) = U(I(A)) | A ⊆ C(A) | A ⊆ D ⊆ X ⇒ C(A) ⊆ C(D) | C(C(A)) = C(A) |
| O(B) = I(U(B)) | O(B) ⊆ B | B ⊆ T ⊆ Y ⇒ O(B) ⊆ O(T) | O(O(B)) = O(B) |

The [unit](src/image_preimage_closure.miz#L74-L117) holds because each
edge from A witnesses its endpoint in I(A). For the
[counit](src/image_preimage_closure.miz#L120-L162), the source of an
image witness passes the row test, so that endpoint belongs to B.
[Order](src/image_preimage_closure.miz#L165-L262) follows by keeping
the witness when the source grows and weakening the target test for
every edge when the target grows.

* [Closure](src/image_preimage_closure.miz#L331-L368). The unit on C(A)
  gives one inclusion. The counit on I(A) gives I(C(A)) ⊆ I(A).
  Apply U to obtain the reverse inclusion.
* [Interior](src/image_preimage_closure.miz#L421-L458). The counit on O(B)
  gives one inclusion. The unit on U(B) gives U(B) ⊆ U(O(B)).
  Apply I to obtain the reverse inclusion.

The guard puts C(A) and U(B) inside X even when some rows are empty.
For X = {a,d}, Y = {b,c} and edges (a,b), (a,c), C({a}) = X and
O({b}) = ∅. The empty row passes and the split row fails the test for
{b}. Both bounds can therefore be strict.

## Scope of the comparison

The bounds specialize [#42](image_preimage_adjunction.md) by reflexivity.
They receive no separate credit. The proof derives them locally and
imports only relations and subset. The new comparisons concern two
ordered inputs and a second pass through each mixed operation. The
two sides are dual under transposition and relative complements.

[Universal preimage algebra](bounded_universal_preimage_algebra.md)
orders U alone and treats paths through two graphs.
[Saturated subset closure](saturated_subsets.md) concerns set operations
on fiber-constant subsets. The stopped surjection [recovery](image_preimage.md)
and [round trips](equal_fiber_order.md) use existential preimages.
No restriction, rectangle, graph composition, function specialization
or stopped claim was tested. No set construction, choice or new axiom
is required.

## Isolated comparison

Base parent `c6bd2881e463ce5ad25affbf34177704a996e9b3`. Each fresh
offline package contained the six unchanged shared files and this
candidate. The [#42 comparator](image_preimage_adjunction.md#isolated-comparison)
ran on CPU 6 with limits of 55 CPU seconds, 59 wall seconds and 2 GiB
address space. Both stderr streams were empty.

| Attempt | Exit | Stdout bytes | Wall s | Peak RSS KiB |
| --- | ---: | ---: | ---: | ---: |
| Initial | 1 | 145 | 0.60 | 36060 |
| Correction 1 | 0 | 93 | 0.68 | 37172 |

The initial `kernel.theorem.unproved` identified no step. The correction
specialized membership and edge implications and split the order and
equality arguments. The public statement stayed byte-identical.

For carrier sizes 0–2 the finite check covered 31 relations. Each side
had 101 inputs, 40 strict bounds and 213 ordered input pairs. Replacing
U with existential preimage broke the unit 28 times and the counit 16 times.

Local raw evidence in `/tmp/base-closure.GZ9mGWrd/comparisons.tar.gz`
includes the prior screen, packages, commands, identities, streams,
resource records, finite check and manifest. This is an isolated Base
comparison only. No formal admission, pin change or coverage credit.

```text
d4017dd5c8cc1814c5de137b8a4d2594214c6bc1a060cdf0451af480c9127c5b  statement
c3152846f630357c8bbd9edcc9ce18d8d6df852f41359dac4b6b310c5c420082  image_preimage_closure.miz
6c07e86fce65af6614c7c7ef67b401df69117c764dd706b1f34e014aae5aa575  comparisons.tar.gz
```
