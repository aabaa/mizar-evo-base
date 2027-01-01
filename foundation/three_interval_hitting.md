# How many points hit three closed intervals?

[ThreeIntervalHitting](src/three_interval_hitting.miz#L136) classifies three
nonempty closed intervals in a total order. This is an original Base draft
for [N5M02](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8293240391).

Let $I=[a,b]$, $J=[c,d]$ and $K=[e,f]$ on $A$. A point hits an interval
when it belongs to it. **Two points, possibly equal, suffice exactly when
some pair intersects.** The [existence predicates](src/three_interval_hitting.miz#L89)
also give the minimum without counting the members of a finite set.

| Minimum | Condition | Witness |
| --- | --- | --- |
| 1 | Every pair intersects | $u=\max(\max(a,c),e)$ |
| 2 | Some pair intersects and some pair is disjoint | Any point in the intersecting pair and the remaining lower endpoint |
| 3 | No pair intersects | $a,c,e$ |

For example, $[0,1],[1,2],[2,3]$ need two points. The endpoints $1,2$
work, and the first and third intervals are disjoint. Replacing the last
interval by $[1,3]$ leaves $1$ common to all three.

## Proof and dependence on Base #211

* [Lower](src/three_interval_hitting.miz#L325) uses reflexivity, ordered
  endpoints and the interval law. Hence each lower endpoint lies in its
  interval and in $A$. [Three](src/three_interval_hitting.miz#L413) takes all three.
* [Suffices](src/three_interval_hitting.miz#L462) handles the three possible
  pairs separately. The respective second choices are $e,c,a$. The first
  point belongs to $A$ by the interval law. [UseTwo](src/three_interval_hitting.miz#L441)
  introduces the two witnesses without a distinctness condition.
* [Necessary](src/three_interval_hitting.miz#L605) opens both choices.
  Among the six membership statements for two points and three intervals,
  [at least one point hits two intervals](src/three_interval_hitting.miz#L621).
  [AtPoint](src/three_interval_hitting.miz#L575) turns that point into an
  intersection witness. A common point similarly witnesses every pair.
* [Compress](src/three_interval_hitting.miz#L659) derives the common-point
  part of [Base #211](https://github.com/aabaa/mizar-evo-base/blob/a3c730d841315ff272c6312db82e4f9b0c843d5c/foundation/src/three_interval_intersection.miz#L138-L144).
  The seven inputs omit that theorem. The proof specializes its lower-bound
  argument locally, retaining all three independent overlap hypotheses
  inside this implication. No overlap is assumed in the outer theorem.

Specifically, [Cross](src/three_interval_hitting.miz#L263) uses transitivity
through a witness of each pair. It gives $a\le d,c\le b$ from $I,J$,
$a\le f,e\le b$ from $I,K$, and $c\le f,e\le d$ from $J,K$.
Together with $a\le b,c\le d,e\le f$, these place every lower endpoint
below every upper endpoint. Totality supplies $p=\max(a,c)$ and
$u=\max(p,e)$, including ties. By [MaxTest](src/three_interval_hitting.miz#L210),
$u\le t$ whenever $a,c,e\le t$. Applying this to $b,d,f$ puts $u$ in
all three intervals. [The final step](src/three_interval_hitting.miz#L843)
combines the equivalences with the disjoint-pair obstruction.

The saved #211 module matches its passing input byte for byte, SHA-256
`779846e4b04b9d80edc2e9db3dc25df86c25c95edc3a575d171d15421e0c96dc`.
The following lines trace the reused definitions and proof steps.

| Saved #211 lines | Local lines | Use in this proof |
| --- | --- | --- |
| 6–17, 76–81 | [6–17](src/three_interval_hitting.miz#L6), [48–53](src/three_interval_hitting.miz#L48) | Exact interval law and nonempty intersection, 249–323, 375–409, 465–569 |
| 40–60 | [19–39](src/three_interval_hitting.miz#L19) | Total order and carrier endpoints, 151–162, 325–344, 761–815 |
| 62–67, 96–101 | [41–46](src/three_interval_hitting.miz#L41), [61–66](src/three_interval_hitting.miz#L61) | Maximum existence and tests, 165–246, 701–758 |
| 90–94, 294–368, 874–912 | [55–59](src/three_interval_hitting.miz#L55), [249–323](src/three_interval_hitting.miz#L249) | Three applications at 662–700, comparisons at 765–815, common witness at 831–836 |

## Comparison record

The sole locked, offline comparison passed on Base
`966bd357269e7e20ad62211fa444f634ef034749` with the fixed processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. Exit 0, success true, empty
stderr. All seven input digests and the processor digest stayed unchanged.
Module SHA-256
`31a05c30924910f1d90816c63737c70e5ab5791bfb7b4a3c51e77bc8935cf275`.
The structural check counted at most six atoms in each of 148 justifications.

A separate finite search on chains of sizes 1 through 8 checked 82,488
ordered triples, including repeated intervals and singleton intervals.
Of these, 34,176 required one point, 43,560 required two and 4,752 required
three. All 355,014 choices of a pair witness and remaining lower endpoint
worked, including 48,906 equal choices. This comparison grants no formal
admission. The run is closed to replay.
