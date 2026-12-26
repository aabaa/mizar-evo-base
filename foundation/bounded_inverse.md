# Bounded inverse of a relation

[BoundedInverse](src/bounded_inverse.miz) takes sets R and A. Its only
hypothesis is that for all objects x and y, if (x,y) ∈ R then x ∈ A.
In particular, any bound R ⊆ A × B suffices. A may contain unused keys.
R may contain nonpairs or have several edges at either coordinate.

The theorem constructs I ⊆ graph_range(R) × A and proves both laws.

    p ∈ I      ⇔  ∃ x,y ((x,y) ∈ R ∧ p = (y,x))     for every object p
    (y,x) ∈ I  ⇔  (x,y) ∈ R                          for all objects x,y

Every set satisfying the first law equals I. The quantifier includes
competitors with no given bound. The second law alone would miss an
extra nonpair. When R is empty or contains only nonpairs, I is empty.

## Why the bound works

For any set G, the private term `reverse_cut(G,R)` keeps exactly those
members p of G that satisfy the existential test above. This is one
instance of the [Separation derivation](interface.json) on G. In partial
Replacement, send p to itself when the test holds. Equality makes this
functional, and extensionality gives uniqueness. The predicate only
uses p and R. The result plays no role in the bound or the test.

Take G = graph_range(R) × A using the [existing constructors](src/relations.miz).
Each edge (x,y) of R supplies x as a witness for y ∈ graph_range(R).
The hypothesis gives x ∈ A, so (y,x) is in G. The local guards
x ∈ {x} and y ∈ {x,y} hold even when x = y. Thus removing the grid
condition from the membership law loses no information. Injectivity
of the Kuratowski pair gives the second law. Agreement on every object
gives uniqueness by [SetExtensionality](src/extensionality.miz).

## Scope

This original Base result requires no supplied inverse, exact domain,
codomain, functionality or injectivity of R. It leaves the first-coordinate
bound explicit. The private predicates abbreviate formulas. The private
cut relies on the comparison processor's support for bounded descriptions.
The isolated comparison gives no official constructor admission or
independent certification. No MML coverage credit is claimed.
