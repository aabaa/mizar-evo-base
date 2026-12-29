# Foundation

Shared mathematical foundation for Mizar Evolution, packaged as dependency-free `base` 0.1.0; mathematical declaration admission remains pending.

## Scope and dependencies

- TG-based foundations; elementary set membership, subsets and set operations, relations, functions, equality, and the basic logical and mathematical results required by consumers.
- Shared mathematical definitions of Boolean, Nat, Integer and the elementary finite collections and interfaces needed by Stdlib and the initial MML/Formal work. Exact definition ownership and module boundaries follow reviewed dependency and specification requirements; no second executable-only mathematical domain.
- No dependency on Stdlib, MML, Formal or application-specific theories. Keep visibility, notation, registrations and imports as narrow as practical. Do not move advanced results into Foundation merely because they mention a foundational type.

## First delivery

The [subset-transitivity pilot](design.md#subset-transitivity) proves `SubsetTrans` by `SubsetDef` locally for M-SEQ and M1a. At M1b a second module imports the admitted definition and proves the same theorem under strict policy. M1c independently checks that importing client. Each stage needs its own evidence under the admitted specification and approved contracts. No unproved additions to the foundation, artificial evidence or fixture-specific acceptance.

Every object is a mathematical TG set. Static `object` and `set` types remain distinct. The [Foundation design proposal](design.md) explains how to distinguish primitive membership from another predicate written `in`, justify Boolean values and check the first two consumers.

Import `base.subset` or `base.boolean` explicitly; only the processor prelude `core` is implicit. These are ordinary package roots under the [Owner namespace decision](https://github.com/aabaa/mizar-evo/issues/62).

## Elementary relations

`import base.relations;` selects [five set constructors](src/relations.miz).
The [source packet](relations.json) records their original X-REL lines,
the inherited 2026 [context](interface.json) and the existence, uniqueness
and property arguments to check. This is a candidate for admission.

Intersection uses Separation. The unordered pair takes two objects and
returns a set. Its nested application gives the Kuratowski ordered pair.
Product uses two applications of Replacement and union. Range separates
the double union of its argument, so it also applies to sets with nonpair
members. Neither constructor requires a function graph or a registration.

A downstream client can restrict R to keys in m using
`set_intersection(R, cartesian_product(m, graph_range(R)))`.
The prefix proof belongs to the client. This module requires only the
implicit core and adds no package dependency or executable binding.

## Natural ordinals and finite graphs

The [2026 source packet](finite_packet.md) extends the [#48 handoff](finite_enumeration.md)
with candidate predicates and five bounded comparisons, including the
exact cardinal of the empty set. General enumeration and length uniqueness
remain open in Base.

[Taking a prefix](prefix_listing.md) keeps the original reads up to a
given natural length, even when a value occurs on both sides of the cut.

[Filtering a finite listing](filtered_listing.md) constructs a listing
of an intersection when the selected occurrences form a natural prefix.

[Mapping a finite listing](finite_image_listing.md) keeps the original
indices and lists the map's range using a supplied composite graph.

[Constructing the image listing](composed_image_listing.md) supplies that
graph from the bound R ⊆ n × A and proves its exact domain and range.

[Matching enumeration indices](enumeration_index_match.md) gives each
index a unique partner in a second enumeration of the same set. The
separate graph construction stopped at comparison.

[Reversing a finite listing](listing_inverse.md) constructs the relation
from each value to all its indices and characterizes when it is a function
and when it enumerates the indices.

[Selecting the first occurrence](least_occurrence_selection.md) constructs
a right inverse inside a supplied bound. Each value maps to its least
original index, even when the listing repeats values.
