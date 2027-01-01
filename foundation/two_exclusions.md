# Crossing points under two exclusions

[TwoExclusions](src/two_exclusions.miz#L75) gives the two original Base
results in the [owner's SB1/2 specification](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8281860098).
Supply G ⊆ I × J. Every (x,y) in G must be allowed for each of the two
boxes, meaning x ∈ I, y ∈ J and ¬(x ∈ Kᵢ ∧ y ∈ Lᵢ). The exclusions may
overlap or coincide. Their factors need no bounds.

For each i, write Rᵢ when every first coordinate in G lies outside Kᵢ
and Cᵢ when every second coordinate lies outside Lᵢ. All tests quantify
over points. Crossed points need only be allowed, regardless of membership
in G.

## SB1 · Independent directions

For any (x,y) and (u,v) in G, require both (x,v) and (u,y) to be allowed
for both boxes. [SB1](src/two_exclusions.miz#L369) characterizes this by

$$
(R_1 \lor C_1) \land (R_2 \lor C_2).
$$

For one box, a first coordinate in K forces every second coordinate
outside L by crossing with that point. If no first coordinate is in K,
the row condition already holds. Either condition suffices for both
crosses. Applying the argument separately gives the [four alternatives](src/two_exclusions.miz#L389)
R₁R₂, R₁C₂, C₁R₂ and C₁C₂, where juxtaposition means conjunction.

For example, take I = J = {0,1,2}, G = {(0,0),(1,1)} and forbid (2,0)
and (1,2) by singleton factors. Only R₁C₂ holds. Requiring the same
direction for both exclusions would reject this compatible group.

## SB2 · A supplied point

Assume the crosses within G are safe and p = (a,b) is individually
allowed for both boxes. [SB2](src/two_exclusions.miz#L396) says that
(a,y) and (x,b) are allowed for both boxes for every (x,y) in G iff,
for each i,

$$
(R_i \land a \notin K_i) \lor (C_i \land b \notin L_i).
$$

The [single-box test](src/two_exclusions.miz#L158) requires C if a ∈ K
and R if b ∈ L. If a ∈ K then safety of p gives b ∉ L, so C survives.
The other case is symmetric. If both coordinates are outside, either
direction already available for G survives. Conversely, a surviving
direction protects both crosses. [PointTest](src/two_exclusions.miz#L343)
uses this test and the [single-box group criterion](src/two_exclusions.miz#L265)
directly. SB2 does not cite SB1 or its four alternatives.

In the example, (2,1) is allowed but loses the only direction for the
first box. Crossing with (0,0) gives (2,0). For empty G all four
universal conditions hold, and safety of p guarantees a surviving
direction for each box. No distinctness or freshness premise is needed.

## Source and comparison scope

The [Base #177 source](https://github.com/aabaa/mizar-evo-base/blob/4a2d19819975e39db9ad2d687aee9d5ca1f97f2f/foundation/src/safe_rectangle.miz#L105)
at `4a2d19819975e39db9ad2d687aee9d5ca1f97f2f` matches the supplied
patch and the independently reviewed RX2/3 evidence. The article SHA-256
is `9e397b1bf5719021b2f285c29ba9f7948d06a6ebbfd2c907f54dd6e0c98eedad`.
The saved `rx23-safe-rectangle.tar.gz` SHA-256 is
`45409964ce7dfb35cadd58b0caec438412db3f2e32a4b847738f2b48d01335b0`.
That source is outside the fixed Base prefix. The article restates its
point predicates and proves the [RX3 pair criterion](src/two_exclusions.miz#L96)
and uniform-side argument locally. RX2 supplies the single-exclusion
safety interpretation. No maximality result is used.

The local Base statement index, saved sources and task records yielded
no equivalent pair of tests. Y07 tests closure inside the relation,
BX1 tests coverage by two boxes, and RX1 concerns global exchange for
one exclusion. RX1 and the earlier existence and maximality stops remain
closed. The only local witness is an already supplied first coordinate
of a member of G. No set is constructed and no existence result is claimed.

## Isolated comparison

The first and only `mizar verify --locked --offline --message-format json`
comparison on processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`
returned JSON success with exit 0 and empty stderr. The single root
imports `.relations` and `.subset`. Its six support files are those two
sources, lib.rs, both Cargo manifests and Cargo.lock from Base
`966bd357269e7e20ad62211fa444f634ef034749`. All seven input hashes
and the native tool hashes matched after comparison. Static inspection
counted 90 justifications, with at most six atoms each.

The separate finite check covered all six supplied factors on a
three-element universe, counting equivalent choices outside I and J
by multiplicity. It compared explicit mixed pairs with the two tests
for 1,457,707 allowed groups and 5,036,544 supplied-point cases.
Of the compatible groups, 283,346 required mixed directions. The
saved evidence is for this isolated comparison only. Independent
review of SB1/2 and formal admission remain outstanding.
