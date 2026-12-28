# Projection onto the classes determined by membership in B

[MembershipQuotientProjection](src/membership_projection.miz#L26-L49)
takes arbitrary sets A and B. Write I = A ∩ B, D = A ∖ B and let Q
consist of the nonempty members of {I, D}. The projection sends x in A
to I when x belongs to B and to D otherwise. In either case x itself
shows that the selected block belongs to Q.

## Constructing the graph

The [two private descriptions](src/membership_projection.miz#L4-L16)
match the [quotient descriptions](src/membership_quotient.miz#L4-L16).
Separation on A gives D. Separation on the unordered pair {I, D}
retains each set with a member. These membership laws determine D and Q
by extensionality, including when I and D coincide.

The [graph description](src/membership_projection.miz#L19-L24) uses
[CartesianProductDef](src/relations.miz#L20-L25) as the bound for
[Separation](interface.json). For every object p,

    p ∈ P  ⇔  p ∈ A × Q and ∃ x object, C set (p = (x,C) and x ∈ C).

The set binder permits membership in C. The partial identity returning
p when the existential test holds is functional by equality. This gives
existence within the product. The law excludes nonpairs and pairs with
either coordinate outside its bound. [Uniqueness](src/membership_projection.miz#L56-L63)
follows by extensionality on all objects.

## Rows and fibers

Injectivity of the [Kuratowski pair](src/relations.miz#L8-L18) identifies
the two coordinates in the product and incidence tests. Thus (x,C) lies
in P exactly when x ∈ A, C ∈ Q and x ∈ C. The two sides cover A and
are disjoint, giving [exactly one row](src/membership_projection.miz#L65-L131)
per input. For each C in Q, every member already lies in A, so the
[fiber](src/membership_projection.miz#L133-L150) over C is C itself.
Any member of C therefore [witnesses surjectivity](src/membership_projection.miz#L152-L181).

For x and y in A, [their images coincide](src/membership_projection.miz#L183-L206)
exactly when x and y agree on membership in B. This recovers the
[membership equivalence](membership_equivalence.md) on A. If A is empty,
the product has no pairs and surjectivity leaves no blocks, so
[both P and Q are empty](src/membership_projection.miz#L208-L220).

This original Base result imports only `base.relations`. The isolated
source comparison passed at processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
Formal admission and independent certification remain open. EQREL_1 D9
and T65 are motivation only. The nonempty partition and Function types
needed for that connection are absent here. No article credit is claimed.
