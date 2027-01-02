# Which boxes determine the intersection?

[ThreeBoxEssentialBound](src/three_box_essential_bound.miz#L418) is a Base design candidate for
[owner #39, N7M05](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8295957840).
It gives the test and point constructions for each choice of the omitted box.

## Statement

Take two total orders and their supplied coordinatewise product order. Write the three
nonempty closed boxes as $X=[a,b]\times[g,h]$, $Y=[c,d]\times[i,j]$ and
$Z=[e,f]\times[k,l]$. Each pair intersects. The three pairwise witnesses can differ.
Let $H=X\cap Y$ and $C=H\cap Z$. Since $C\subseteq H$, the
[inequality of these sets](src/three_box_essential_bound.miz#L252) means strict widening.

**Removing Z widens the intersection exactly when at least one row below holds.**
The last column gives a point in $H$ outside $Z$ for every applicable row.
Choose $u$ in all three horizontal intervals and $v$ in all three vertical intervals.

| Boundary | Strict test | New point |
| --- | --- | --- |
| [Left](src/three_box_essential_bound.miz#L2532) | $a<e$ and $c<e$ | $(\max(a,c),v)$ |
| [Right](src/three_box_essential_bound.miz#L2592) | $f<b$ and $f<d$ | $(\min(b,d),v)$ |
| [Bottom](src/three_box_essential_bound.miz#L2660) | $g<k$ and $i<k$ | $(u,\max(g,i))$ |
| [Top](src/three_box_essential_bound.miz#L2720) | $l<h$ and $l<j$ | $(u,\min(h,j))$ |

A tie rules out that row. No successor, midpoint or density hypothesis is needed.
The [four witness predicates](src/three_box_essential_bound.miz#L256) require the actual
ordered pair to belong to the retained intersection and miss the omitted box.

## How the proof uses #234

The [published source](https://github.com/aabaa/mizar-evo-base/blob/11fcc072c8e8ef630ec3cbda54ecec858b80f2b2/foundation/src/product_three_intervals.miz#L233)
matched both the supplied Git archive and the successful saved #234 input.
The isolated comparison imports only relations and subset. It rederives the relevant
parts of #234 locally. Lines 419–425 retain its exact hypotheses. The evidence file
`sources.stdout` maps 25 unchanged definitions and the reused proof ranges.
The new axis conclusion records strict tests and escaping endpoints.

* The [product law](src/three_box_essential_bound.miz#L1524) gives the rectangle
  identity in Cuts. SplitBox uses the named cuts and ordered endpoints at
  2215, 2232 and 2249. Intersect and BoxTest project the three overlaps at
  2267–2329. Totality applies separately to the factors at
  [2340–2371](src/three_box_essential_bound.miz#L2340) and
  [2389–2420](src/three_box_essential_bound.miz#L2389).
* On the first axis write $p=\max(a,c)$ and $q=\min(b,d)$. Cross uses
  the three overlaps at 1192, 1205 and 1218. [Meet](src/three_box_essential_bound.miz#L1274)
  supplies the retained span with both endpoints. The other two overlaps give
  $p\le f$ and $e\le q$ at 1292 and 1300. [Find](src/three_box_essential_bound.miz#L1313)
  then gives a triple common point. [Delete](src/three_box_essential_bound.miz#L1325)
  uses that span, a retained point and the third closed interval to test equality by
  membership of both $p$ and $q$.
* Consequently $p$ misses the third cut exactly when $e\nleq p$.
  Because $p$ dominates both retained lower ends and equals one of them,
  $e\le p$ iff $e\le a$ or $e\le c$. Totality converts the negation to
  [two strict comparisons](src/three_box_essential_bound.miz#L1347).
  [The dual argument](src/three_box_essential_bound.miz#L1413) handles $q$.
  Lines 1488–1508 take the exposed endpoint itself.
* [Cancel](src/three_box_essential_bound.miz#L2467) compares the two inhabited
  rectangles. Project needs an opposite-axis point at 2070 and 2090.
  The retained witnesses come from the first overlap and the full witnesses
  from 2373 and 2422. The [criterion](src/three_box_essential_bound.miz#L2453)
  follows from the two axis tests. The four constructions use those full witnesses
  at 2537, 2597, 2665 and 2725. [Flip](src/three_box_essential_bound.miz#L2735)
  preserves overlaps when the designated-box argument is applied at 2796, 2819 and 2842.

## Distinct assignment

When all three removals widen, [each box has a qualifying row](src/three_box_essential_bound.miz#L2847).
Two boxes qualifying for the same row would force opposite strict comparisons.
The [finite disjunction](src/three_box_essential_bound.miz#L330) encodes an injection
from the three labelled positions to the four boundary labels. Fix a qualifying row
for X. Y and Z still have choices among the other three rows. Removing the diagonal
leaves six ordered pairs for each of the four X choices. The proof derives these
cases at 3007, 3028, 3049 and 3070, so it also covers boxes with multiple qualifying rows.

## Comparison record

The first and only locked offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` exited 0 with success true
and empty stderr. All seven inputs and the executable were unchanged.
The module SHA-256 is `d819992a4a20553b7e80c2f9e8380f8b1de013e77a1673cb49be82ae60c9fab2`.

The static estimate covered 549 justifications, with a maximum of six atoms.
Enumeration on pairs of chains of sizes one through four checked 940,800 removals
and 675,540 point constructions. All 24 assignments occurred. Both checks are
supplementary. The comparison is closed. Independent audit and admission remain open.
