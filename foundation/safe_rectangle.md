# Safe rectangles after one rectangular exclusion

[SafeRectangleClassification](src/safe_rectangle.miz#L105) is an original
Base proof for arbitrary supplied sets I, J, K, L. A point (x,y) is allowed
when x ∈ I, y ∈ J and the two memberships x ∈ K and y ∈ L do not both hold.
All products and differences below abbreviate pointwise conditions. K and L
may extend beyond the outer bounds.

## RX2 · Safety and maximality

Take U ⊆ I and V ⊆ J. The product is safe **iff every x in U lies outside
K or every y in V lies outside L**. Indeed, one x in U that belongs to K
forces every y in V outside L. Either uniform restriction suffices.
This includes empty products. For nonempty products, the supplied side
bounds also follow from product containment by fixing one point on each side.

For maximality, supply p ∈ U and q ∈ V. A row extension supplies a ∈ I
outside U which pairs safely with **all** of V. The proof
[takes the new point](src/safe_rectangle.miz#L179) (a,q). A column
extension supplies b ∈ J outside V and the new point (p,b), with all
of U safe against b. Each new point witnesses strict enlargement by the
whole row or column. Conversely, a strictly larger safe rectangle must
contain a point with a new coordinate. That coordinate works against the
entire old opposite side by rectangularity. This explains why the formal
predicate `maximal_safe` tests safety and absence of the two extensions.

An outside row always fits. A row in K fits exactly when V misses L.
Thus blocking all extensions requires every outside row and, when V
misses L, every row. The column argument interchanges the axes. Combined
with safety, this gives precisely the following alternatives.

| Type | Required supplied sides | Additional condition |
| --- | --- | --- |
| Row strip | U = I ∖ K and V = J | If J misses L then U = I |
| Column strip | U = I and V = J ∖ L | If I misses K then V = J |

For example, if J misses L the whole outer rectangle is safe, so a
proper row strip admits an extra row. If both axes miss their exclusions
the two descriptions coincide. Empty strips cannot meet the anchor
premises. If an outer side is empty or both sides are wholly excluded,
there is no nonempty safe product. No existence of a maximal pair is assumed.

## RX3 · Common strips for pairs and groups

For two allowed points (x,y) and (u,v), any common safe rectangle must
allow (x,v) and (u,y). Conversely, if both crosses are allowed, either
both rows miss K or both columns miss L. Indeed, if either row lies in K,
its original and crossed points force both columns outside L. Either
alternative puts the points in one of the two safe strips, with no
maximality requirement. The formal conclusion uses `share_strip` for
this common pointwise description.

For a supplied group G of allowed points, suppose every pair shares a
strip. If a point has first coordinate in K, pairing it with each member
forces every second coordinate outside L. Otherwise every first coordinate
is outside K. Conversely, one uniform restriction works for every pair.
This includes empty groups and singletons. Only ordered-pair memberships
of G matter. No family of strips or choices of pairwise witnesses is needed.

## Scope and verification

The saved RX1 attempt (source SHA-256
`b3c01298a8c5b7aeecf4c1014c31fc429072a3853cc018769d1e116025985d43`)
exited 1 with `base: expected one Mizar source closure` before proof checking.
Its saved checksums matched. Neither version was replayed or imported.
RX1 concerns global exchange of all allowed points. Here the supplied
sides and groups vary within one fixed exclusion. The group conclusion
gives a single side for the whole group even when global exchange fails.
The extension test uses the specific exclusion rule throughout. It does
not reconstruct N7 for arbitrary relations.

The one isolated `mizar verify --locked --offline --message-format json`
comparison on processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`
returned JSON success, exit 0 and empty stderr. Static preflight found a
single root importing `.relations` and `.subset`, and 87 proof steps with
at most six atoms per step. The seven inputs were the article and six
unchanged files from Base `966bd357269e7e20ad62211fa444f634ef034749`
(workspace manifest and lockfile, Foundation manifest, lib.rs, relations.miz
and subset.miz). All input and tool hashes matched after verification.

The independent finite check ranged I, J, K and L over all subsets of a
three-element universe. It checked 46,656 side choices, including 14,823
nonempty safe rectangles and 3,099 maximal ones, plus 23,616 ordered pairs
of allowed points and 39,385 groups. It compared extensions with strict
product containment and common strips with containment in enumerated safe
rectangles. The verifier result applies to the isolated article and its support.
