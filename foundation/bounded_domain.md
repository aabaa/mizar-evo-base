# Exact domain and access restriction

[BoundedDomainRestriction](src/bounded_domain.miz) assumes that every
ordered pair (x,y) in R has x in A. The set A may contain unused rows.
There is no condition on the second coordinates, and R can contain
nonpairs. The theorem constructs one D ⊆ A before any selection is made.

    x ∈ D  ⇔  ∃ y (x,y) ∈ R

This holds for every object x. Any set with this law equals D, even
without a stated bound. In particular, two different bounds covering
the same rows give the same domain. Empty and nonpair-only inputs
give the empty domain.

## Selecting edges

For any sets M, X and Y the theorem then constructs

    T = (R ∩ M) ∩ (X × Y)  ⊆  D × Y.

The permitted edges M and the row and column sets X and Y are
independent. Neither X ⊆ A nor M ⊆ R is required. For every object p
and all objects x and y the theorem gives both tests.

    p ∈ T      ⇔  p ∈ R ∧ p ∈ M ∧ ∃ a ∈ X, b ∈ Y (p = (a,b))
    (x,y) ∈ T  ⇔  (x,y) ∈ R ∧ (x,y) ∈ M ∧ x ∈ X ∧ y ∈ Y

Every set satisfying the first test equals T. The product excludes even
a nonpair shared by R and M. Pair tests alone cannot detect an extra
nonpair in a competing set.

Taking M = R gives ordinary two-sided restriction. Taking X = D then
selects columns in Y using the domain just constructed. For a selection
that no rectangle can express, let R contain all four edges on two
distinct objects a and b, let X = Y = {a,b} and let M contain just the
two diagonal edges. Both rows and both columns survive, yet neither
cross edge survives. In general D is the domain of R. A selection may
remove every edge of a row in D ∩ X.

## Proof and scope

The only new set description is the private `row_cut(R,A)`. It filters
A by the fixed predicate “some y has (x,y) ∈ R”. In the
[interface derivation of Separation](interface.json), use partial
Replacement with P(u,x) given by u = x and this predicate on x.
Equality gives functionality, substitution gives the guarded membership
law and extensionality gives uniqueness. This explains the mathematical
basis for this one bounded description. No general rule is introduced.

The bound on R removes the A test from the law. The proof's local
guard y ∈ {y} holds for every witness. The restriction uses only the
[existing intersection and product](src/relations.miz). The edge itself
witnesses that its row belongs to D. Kuratowski injectivity gives the
pair test, and [extensionality](src/extensionality.miz) compares both
kinds of candidates on every object.

This original Base theorem relies on comparison support for the private
bounded description and the parent constructors. It requires no inverse,
supplied domain or new graph representation. Unbounded domain existence,
constructor admission and independent certification remain open. No
MML item or article credit is claimed.
