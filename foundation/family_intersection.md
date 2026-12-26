# Intersection of a nonempty family

[NonemptyFamilyIntersection](src/family_intersection.miz) takes sets F and A
with A ∈ F. It constructs one set I satisfying both tests

    x ∈ I  ⇔  for every Y ∈ F, x ∈ Y       for every object x
    X ⊆ I  ⇔  for every Y ∈ F, X ⊆ Y       for every set X

The first test determines I uniquely among all sets. In particular, choosing
another member as A gives the same result. The second test makes I the
greatest lower bound of F under inclusion. If ∅ ∈ F then I = ∅, even when
the chosen A is nonempty. There is no conclusion for F = ∅.

## Why one member suffices

The [TG context](interface.json) interprets both type guards over the whole
domain. The source binds Y as a set, so the test covers every member of F
and uses a set as the right operand of membership. The object x appears
only on the left. No object-to-set conversion is needed.

Write P(x) for membership in every set in F. The private description
`common_part(A,F)` uses the partial identity on A defined by y = x and P(x).
For a fixed input y, any two outputs both equal y. The existing partial
Replacement argument therefore gives an image containing x exactly when
some y ∈ A equals x and P(x) holds. This is equivalent to x ∈ A and P(x).
Since A ∈ F, P(x) already implies x ∈ A, giving the unrestricted first test.

For the second test, each subset of I lies in every family member under
inclusion. Conversely, let X be any lower bound and x ∈ X. Every Y ∈ F
contains X as a subset, so x passes P and belongs to I. A lower bound
that itself belongs to F must equal I by mutual inclusion and
[extensionality](src/extensionality.miz). Applying this to ∅ proves the
empty-member case.

This original X-BASE proof uses the existing bounded description in isolated
comparison scope. It introduces no public operation or general rule.
Declaration admission, independent certification and MML credit remain open.
