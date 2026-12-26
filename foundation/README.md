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
second set itself. Constructor existence and article completion remain open.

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

### Rectangular restrictions and range

Write R ∩ (A × B) for `set_intersection(R,cartesian_product(A,B))` and
rng(R) for `graph_range(R)`. The following original Base laws use
arbitrary sets and object coordinates.

- [Range membership](src/restriction_range.miz) requires a single witness.
  A value b occurs exactly when b ∈ B and some a ∈ A has (a,b) ∈ R.
- [Column restriction](src/restriction_columns.miz) gives
  rng(R ∩ (A × B)) = rng(R) ∩ B if R ⊆ A × D. This bound is sufficient.
- [Successive restrictions](src/restriction_nested.miz) by A × B and C × D
  reduce to one restriction by (A ∩ C) × (B ∩ D).
  [Monotonicity](src/restriction_order.miz) allows R and both factors to
  grow simultaneously.
- [Empty range](src/range_empty.miz) means R contains no ordered pair.
  Nonpair members do not contribute values.
- [Range inclusion](src/range_transfer.miz) holds exactly when every value
  witnessed in R has a witness in S. The first coordinates can differ.

[Restricted range matching](src/range_matching.miz) compares two sets on
the columns in B. Suppose rng(S) ∩ B ⊆ rng(R). Then
rng(S ∩ (A × B)) = rng(R) ∩ B exactly when every b ∈ rng(R) ∩ B has
some y ∈ A with (y,b) ∈ S. No condition is imposed outside B.

For example, let R = S = {(x,b),(y,b)} with x ≠ y, A = {y} and B = {b}.
The restriction retains the value b even though no D gives R ⊆ A × D.
If the edge (y,b) is removed from R and S, the restricted range becomes
empty while rng(R) ∩ B still contains b.
