# Bounded relation composition

[BoundedComposition](src/bounded_composition.miz) follows R first and S
second. For sets A, B, R and S it requires only R ⊆ A × B. It constructs
a unique set C with the following law for **every object** p.

    p ∈ C  ⇔  ∃ x,z ( (∃ y ((x,y) ∈ R ∧ (y,z) ∈ S)) ∧ p = (x,z) )

The theorem also gives C ⊆ A × graph_range(S) and the direct edge test
for (x,z). The same y must witness both edges. Neither input needs to be
single-valued or inhabited. Nonpairs in S cannot contribute a path.

## Construction

The private functor `path_cut(G,R,S)` separates the objects satisfying
the path test inside any set G. Its bound is independent of the result.
For fixed G, R and S the [Separation derivation](interface.json) uses
partial Replacement with output equal to the input whenever the test
holds. Equality gives functionality and extensionality identifies the
cut. The three private predicates only abbreviate formulas.

Take G = A × graph_range(S). For a path through y, membership of (x,y)
in R places it in A × B. Kuratowski injectivity gives x ∈ A. The second
edge (y,z) witnesses z ∈ graph_range(S). Hence (x,z) survives the grid
bound. The proof uses x ∈ {x}, z ∈ {x,z} and y ∈ {y} to retain arbitrary
witnesses during these steps. They impose no distinctness conditions.

Injectivity recovers the edge test from the object law. For uniqueness,
compare membership in any competing set D with the same path formula.
[Extensionality](src/extensionality.miz) gives D = C without a bound on D.
Testing pairs alone would allow D to contain an extra nonpair.

## Scope

This is original Base support for relation graphs and composition. It
uses the existing [constructors](src/relations.miz) and [subset](src/subset.miz)
on object coordinates. The result leaves the bound on R explicit and
requires no supplied composite, domain or inverse. It adds no public
constructor or relation representation. The proof depends on processor
support for bounded separation and the parent constructors. Declaration
admission and independent certification remain open. No MML item or
article credit is claimed.
