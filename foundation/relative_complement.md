# Relative complement and recovery of intersection

[RelativeComplement](src/relative_complement.miz) constructs one set D for
any two sets A and B. For every object x and every set X it proves

    x ∈ D      ⇔  x ∈ A and x ∉ B
    X ⊆ D      ⇔  X ⊆ A and every member of X lies outside B
    x ∈ A ∩ B  ⇔  x ∈ A and x ∉ D

The first law determines D uniquely. The second makes D the greatest
subset of A disjoint from B. The third identifies the unique difference
of A and D with the [existing intersection](src/relations.miz).
Both uniqueness statements compare against arbitrary sets.

No inclusion or nonemptiness premise is needed. For example, with
A = {a,b} and B = {b,c} for distinct a, b, c, the first difference is
{a} and the second is {b}. Recovering all of B would require B ⊆ A.

## Construction and scope

The private description `difference_cut(A,B)` filters A. In the
[Foundation derivation of Separation](interface.json), specialize partial
Replacement to the relation that sends y to x exactly when y = x and
x ∉ B. Two outputs for the same input equal that input. Substitution in
the image law gives the first equivalence. This explains the bound used
by the comparison processor. The private predicate `difference_law`
only abbreviates the all-object test.

Unfolding [subset](src/subset.miz) gives the second equivalence.
For the third, an object in A fails the first test exactly when it
belongs to B. In each uniqueness proof, the candidate and witness agree
on every object, so [extensionality](src/extensionality.miz) applies.

This is original Base support. It relies on the existing treatment of
bounded descriptions and adds no public functor or general rule.
Declaration admission and independent certification remain open.
No MML item or article credit is claimed.
