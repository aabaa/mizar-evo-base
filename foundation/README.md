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

## Equality from membership

[Subset antisymmetry](src/subset_antisymmetry.miz) follows from mutual
inclusion and [set extensionality](src/extensionality.miz). The same
extensionality theorem gives uniqueness for the membership laws of a
[singleton](src/singleton_uniqueness.miz), an
[unordered pair](src/unordered_pair_uniqueness.miz) and a
[general union](src/union_uniqueness.miz) (MML 5.106.1517 TARSKI:D1, D2
and D4). Each law ranges over every object. The pair may have equal
arguments and the family may be empty.

These original proofs compare two given sets. Each local `take` uses the
second set itself. Article completion remains open.

[Singleton existence](src/singleton_existence.miz) supplies the other
obligation for TARSKI:D1 (MML 5.106.1517, lines 35–42). For any object a,
`unordered_pair(a,a)` has exactly the members equal to a. This uses
`UnorderedPairDef` and introduces no singleton constructor.

## Empty sets and disjointness

[EmptySetExists](src/empty_subset.miz) takes the primitive TG literal
`{}` as a subset of an arbitrary set A and proves that no object belongs
to it. A may itself be empty. The statement retains the outer quantifier
over A. In first-order semantics the set sort is inhabited, so one can
instantiate A to obtain an empty set. The standalone existential did
not pass the source check.

[EmptySetIdentification](src/empty_set_identity.miz) uses extensionality
to prove that U has no members exactly when U = ∅. This identifies any
two such sets with the same literal. These original arguments address
the emptiness condition and existence in MML 5.106.1517 XBOOLE_0:D1
and A39 (lines 49–66) and its relation to D2 (68–70). They introduce
no functor or registration.

[DisjointIntersectionWitness](src/disjoint_intersection.miz) takes `{}`
and proves that it satisfies the intersection law exactly when A and B
share no object. For a supplied intersection I,
[IntersectionEmptyTest](src/intersection_empty_test.miz) compares I with
an explicit empty E. Both membership agreement with E and equality to E
are equivalent to the intersection law for E. At each object x this
gives x ∉ I iff x does not belong to both factors. These are the disjoint
case of XBOOLE_0:D4 (102–110) and the criterion in D7 (154–157).

Two special cases of XBOOLE_0:D5 (125–133) check the difference law
for every object. [SubsetPartition](src/subset_partition.miz) takes A
and `{}` for the intersection and difference when A ⊆ B.
[DisjointDifferenceWitness](src/disjoint_difference.miz) takes A for the
difference when B and A share no object. The proofs use the existing
membership test `intersection_law` and require no intersection constructor.

All six modules passed individually as single entries against the fixed
Base parent `e419910f8a58f92c0c7420d4f590928d734a0b76` with the series 5
comparison processor. The results are aggregate package checks. General
intersection, difference, subset family, bounded ordered-pair set, product
and union existence remain open here. Declaration admission and independent
review remain pending.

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

### Uniqueness of intersection

[IntersectionUniqueness](src/intersection_uniqueness.miz) compares any two
sets U and V satisfying the membership law of XBOOLE_0:D4 (MML 5.106.1517,
lines 102–124, uniqueness at 111–122). For each object x, both tests reduce
to x ∈ A and x ∈ B. The proof uses V as the witness of membership agreement
and applies set extensionality. The predicate `intersection_law` names that
test for a given set. The theorem spells out both hypotheses and needs
neither the intersection constructor nor an existence assumption on A ∩ B.

### Product uniqueness and the ordered pair

[CartesianProductUniqueness](src/product_uniqueness.miz) covers the
uniqueness obligation of ZFMISC_1:D2 (MML 5.106.1517, lines 96–98 and
130–136). For each object p, membership in either supplied set is equivalent
to the existence of a ∈ A and b ∈ B with p = (a,b). Thus the sets agree on
every object and set extensionality identifies them. The two predicates
abbreviate this test and its universal closure. The proof needs no product
term, coordinate injectivity or nonemptiness assumption.

[KuratowskiWitness](src/kuratowski_witness.miz) connects TARSKI:D5
(lines 125–128) to the D2 and D1 membership laws. Given sets U, S and K
with exactly the members of {a,b}, {a} and {U,S}, respectively, pair and
singleton uniqueness identify the inner sets, even when a = b. Pair
uniqueness then identifies K with the outer pair. The existing
`OrderedPairDef` gives the final equality. Its set result widens to the
original object result.

Both arguments are conditional. Independent existence for unordered
pairs, intersections, ranges and products remains open here, as do
declaration admission and independent certification.

### Laws using the five constructors

The following native theorem modules import the existing declarations.
Membership, commutativity and idempotence for intersection remain in
`SetIntersectionDef`. Declaration admission and independent review are pending.

- [Intersection bounds](src/intersection_bounds.miz) give both inclusions
  and the equivalence C ⊆ A ∩ B iff C ⊆ A and C ⊆ B.
- [Unordered pairs](src/pair_equality.miz) are equal exactly when their
  entries match in either order. [Kuratowski pairs](src/ordered_pair_injectivity.miz)
  require a match in order. Both laws allow repeated entries and arbitrary objects.
- [Product membership](src/product_membership.miz) characterizes
  (a,b) ∈ A × B by a ∈ A and b ∈ B.
- [Projections](src/range_projection.miz) recover both coordinates of an
  edge in a subset of a product. A value b occurs in the range of A × B
  exactly when b ∈ B and some object belongs to A. For arbitrary R and S,
  the range of R ∩ S lies in the intersection of their ranges.
- [Range bounds](src/range_bounds.miz) show that inclusion preserves
  range inclusion and that R ⊆ A × B implies `graph_range(R)` ⊆ B.
  No functionality or nonemptiness premise is needed.

Statement references in MML 5.106.1517 are XBOOLE_0:D4 and XBOOLE_1:T17–T19
for intersection, TARSKI:D2 and D5 for the pair laws, XTUPLE_0:T1 for
injectivity and XTUPLE_0:D13 and T28 for range and its intersection bound.
The product and other supporting results are original Base arguments.

### Products and common range witnesses

These original native proofs use the same five constructors. All factors
are arbitrary sets and all coordinates are objects.

- [Product monotonicity](src/product_order.miz) lifts A ⊆ C and B ⊆ D to
  A × B ⊆ C × D. [Product intersection](src/product_intersection.miz)
  gives (A × B) ∩ (C × D) = (A ∩ C) × (B ∩ D).
- [Nonemptiness](src/product_inhabited.miz) of A × B is equivalent to
  nonemptiness of both A and B. [Factor recovery](src/product_factors.miz)
  uses one member of A × B to deduce A = C and B = D from A × B = C × D.
  If B is empty, changing A leaves A × B empty.
- [Product range](src/product_range.miz) gives `graph_range(cartesian_product(A,B)) = B`
  when A has a member. B may be empty.

For [range intersection](src/range_intersection.miz), `preimages_agree(R,S)`
means that (x,b) ∈ R and (y,b) ∈ S imply x = y for every b, x and y.
Under this condition the range of R ∩ S equals the intersection of the
ranges. A [common row](src/product_range_intersection.miz) suffices when
R ⊆ {a} × B and S ⊆ {a} × D. Here {a} is `unordered_pair(a,a)`.

Single-valuedness of each graph alone would allow R = {(x,b)} and
S = {(y,b)} with x ≠ y. The ranges then share b but the graphs are
disjoint.

### Relations and their fibers

These native proofs allow empty relations, repeated entries and arbitrary
`object` coordinates. They require neither functionality nor finiteness.

- [RelationCoordinates](src/relation_coordinates.miz) takes a set whose
  members are pairs. For each member it gives coordinate witnesses and
  proves agreement of any two representations by `OrderedPairInjectivity`.
  [BoundedCoordinates](src/bounded_coordinates.miz) needs only R ⊆ A × B.
  It produces a representation in the two factors for every member and
  bounds every representation, including the second coordinate in the range.
- [Projections](src/relation_projections.miz) use a supplied D with
  x ∈ D iff some (x,y) ∈ R. The right projection is `graph_range(R)`.
  Each supplied projection is unique. Independent row and column witnesses
  give membership in D × `graph_range(R)` and need not give an edge of R.
  The uniqueness results correspond to MML 5.106.1517 XTUPLE_0:D12
  (lines 354–356, 371–383) and D13 (384–386, 401–413). The other results
  here are original Base arguments.
- [Restriction](src/relation_restriction.miz) uses R ∩ (X × `graph_range(R)`).
  Its range consists exactly of values reached from X. Taking X = {x}
  gives the fiber at x. [RestrictionWitness](src/restriction_witness.miz)
  identifies the same set from supplied product and intersection laws.
- [Inversion](src/relation_inverse.miz) exchanges the coordinates.
  B × A witnesses the inverse of A × B even for empty factors.
  [Composition](src/relation_composition.miz) follows R then S through
  one common middle object. `CompositionFiber` constructs the endpoints
  reachable from x by taking the image under S of the fiber of R at x.

The inverse and composition laws test every object of the candidate set.
They give conditional uniqueness. General existence of a domain, inverse
or composite remains open here. The displayed constructions use the
existing Base terms and inherit their pending admission status.

#### Series 5 comparison

Base parent `fdd113ec5ca9e42c664e90123a3bcceafa4dc4ec` has tree
`64265484c9b1577f3acfe32eb0cd2f60f1d45761`. The supplied comparison
processor at revision `b909a5faba5cb31877c17e0d6f6359db3972eb55` had SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
Each new module separately returned exit 0 and aggregate `success:true`
with `mizar verify --locked --offline --message-format json` in the
unchanged template. Its dependency `../../../../base/foundation` resolved
to the fixed parent clone. The extra combined check required a single
source closure. An import-only root failed with `checker.definition.empty`
and a separate consumer theorem stopped at `kernel.theorem.unproved`.

These results supply no per-theorem Kernel certificates or full MML item
acceptance. Formal pin, typing, axioms, TCB and admission remain unchanged.
HOLD remains in effect.
