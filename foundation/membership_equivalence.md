# Equivalence by membership in a set

[MembershipEquivalence](src/membership_equivalence.miz#L13-L30) constructs
the largest relation E on A whose edges preserve membership in B. Both
sets are arbitrary. For all objects x and y,

    (x,y) ∈ E  ⇔  x ∈ A and y ∈ A and (x ∈ B ⇔ y ∈ B).

For example, let A = {a,b,c} and B = {b,d} with distinct elements.
The classes are {a,c} and {b}. No edge reaches d. If A is empty, E is
empty. If B contains all of A or misses all of A, E is the whole square.

## Construction and proof

The [private witness](src/membership_equivalence.miz#L5-L11) selects
objects p in A × A for which p ∈ B × A and p ∈ A × B have the same truth
value. This includes the case where both tests fail. The square supplies
the set for [Separation](interface.json). The partial rule that returns
its input exactly when the tests agree is functional by equality.
The resulting law determines membership for every object, excluding
stray nonpairs and giving uniqueness by extensionality.

The [product and pair laws](relations.json) reduce the two tests on the
square to x ∈ B and y ∈ B. Each element of A agrees with itself, agreement
is symmetric, and agreement of x with y and y with z gives agreement of
x with z. For **any** set S, expanding [inclusion](src/subset.miz) shows
that S ⊆ E exactly when S ⊆ A × A and the two tests agree on every
member of S. S need not itself be an equivalence relation.

## Uses and scope

This original Base result supplies the three relation laws for
[RELAT_2](https://github.com/aabaa/mizar-evo-mml/blob/6d00c7bc19892fb449888031d4f12c8abbd1de57/doc/design/first100/articles.tsv#L17),
a square inclusion criterion for
[RELSET_1](https://github.com/aabaa/mizar-evo-mml/blob/6d00c7bc19892fb449888031d4f12c8abbd1de57/doc/design/first100/articles.tsv#L20),
and an example for
[EQREL_1](https://github.com/aabaa/mizar-evo-mml/blob/6d00c7bc19892fb449888031d4f12c8abbd1de57/doc/design/first100/articles.tsv#L92).
In the last application, the edge test gives the class of an element
of A as A ∩ B if it belongs to B, and A ∖ B otherwise. This class
description is an informal consequence. The theorem constructs E alone.

The isolated comparison passed after a proof-only correction at processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. Declaration admission and
independent certification remain open. No downstream article was checked
or credited.
