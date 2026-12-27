# Deleting edges from a relation

[RelationDifference](src/relation_difference.miz) constructs one set D
for arbitrary sets R and S. For every object p and all objects x and y,

    p ∈ D      ⇔  p ∈ R and p ∉ S
    (x,y) ∈ D  ⇔  (x,y) ∈ R and (x,y) ∉ S.

The first test gives D ⊆ R. If every member of R is an ordered pair,
every member of D therefore has the same property. S may contain nonpairs
or edges outside R. No product bound or supplied result is needed.

The first test also gives uniqueness among **all sets** by extensionality.
Testing only edges would miss an extra nonpair. For a general set R,
any nonpair in R outside S survives in D. Such a member contributes
nothing to [graph_range](src/relations.miz).

## Restrictions and range

For every set G, the theorem gives the full membership law of
(R ∩ G) ∖ (S ∩ G) for D ∩ G. Indeed, once p belongs to G, excluding
p from S ∩ G is equivalent to excluding it from S.

A value y survives in the range exactly when some x has (x,y) in R
and that same edge is absent from S. Restricting D to A × B adds
x ∈ A and y ∈ B to this test. For example, if a ≠ b, deleting (a,y)
from {(a,y),(b,y)} leaves y in the range via b. Restricting the
remaining graph to {a} × {y} removes y. Subtracting ranges would
already have lost y before the restriction.

## Construction and scope

The module uses the private bounded description from Base #24
(`1273f579204f42d63d8f2c67558b2b1c5a478113`, lines 8–12 of
`foundation/src/relative_complement.miz`) verbatim. Its name is local.
The [Foundation Separation argument](interface.json) specializes partial
Replacement to y = p and p ∉ S for inputs y in R. Each output equals
its input, so the rule is functional. This explains the bound in the
description. The source uses the processor's existing treatment of
bounded descriptions and extensionality.

This is original Base support. It adds no public constructor or type
registration. Declaration admission and independent certification
remain open. No MML item or article credit is claimed.
