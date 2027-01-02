# Prescribing one of two points for three closed intervals

[SpecifiedPointThreeIntervals](src/specified_point_three_intervals.miz#L138)
is an original Base candidate for [N6M06, item 6](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8294618564).

Let $R$ totally order $A$, let $I=[a,b]$, $J=[c,d]$, $K=[e,f]$ be
nonempty closed intervals in $A$, and fix $p\in A$. **There is a second
choice $q\in A$ hitting all three together with $p$ iff every disjoint
pair has a member containing $p$.** The two choices may coincide, as in
Base #225. Requiring distinctness unconditionally would fail on a
singleton carrier.

When the minimum is two, the [full set of choices](src/specified_point_three_intervals.miz#L119) satisfies

$$
\{q\in A: \{p,q\}\text{ hits } I,J,K\}
= \bigcap_{X\in\{I,J,K\},\ p\notin X} X.
$$

Every member differs from $p$. This equality also covers ineligible
points. For example, on the integers take $[0,1],[1,4],[3,5]$. With
$p=0$ the choices are $3,4$. With $p=2$ the remaining intervals are
disjoint and there are no choices.

## Premises and inference

[The interval law and endpoint guards](src/specified_point_three_intervals.miz#L6)
require both endpoints in $A$ in increasing or equal order, and characterize
membership for every object. The intervals may repeat. No pairwise
intersection hypothesis appears in the theorem.

**Necessity.** [Lines 604–651](src/specified_point_three_intervals.miz#L604)
open the partner supplied by #225's definition. For each pair $X,Y$,
coverage gives $p\in X\lor q\in X$ and $p\in Y\lor q\in Y$. If $p$
misses both, [Share](src/specified_point_three_intervals.miz#L343)
uses $q$ as a witness in $X\cap Y$. Thus a disjoint pair cannot be missed.

**Sufficiency.** [Lines 667–682](src/specified_point_three_intervals.miz#L667)
extract the three implications separately. Any two intervals missed by
$p$ must intersect. [UsePoint](src/specified_point_three_intervals.miz#L654)
requires both $q\in A$ and coverage before introducing the partner.

| Intervals missed | Choice of $q$ | Inference |
| --- | --- | --- |
| None | $p$ | [Use the supplied carrier premise](src/specified_point_three_intervals.miz#L684) |
| One | Its lower endpoint $a,c$ or $e$ | [Reflexivity and the endpoint guards](src/specified_point_three_intervals.miz#L322) give [the three choices](src/specified_point_three_intervals.miz#L699) |
| Two | Any witness of their intersection | [Open each possible pair](src/specified_point_three_intervals.miz#L752) and recover carrier membership from the interval law |
| Three | $u=\max(\max(a,c),e)$ | [AllLeft](src/specified_point_three_intervals.miz#L871) forces all three overlaps, [Triple](src/specified_point_three_intervals.miz#L875) applies the common-point implication |

[Lines 912–924](src/specified_point_three_intervals.miz#L912) combine these
cases. For instance, if $p\in I$, either it hits all three, misses only
$J$ or $K$, or misses both and the test for $J,K$ supplies their overlap.

**Exact candidates.** The minimum-two premise is #225's
`two_hits(A,I,J,K) & not one_hit(I,J,K)`. Its negative part suffices.
[Lines 928–949](src/specified_point_three_intervals.miz#L928) use
`Compress` and `Gap` to infer a disjoint pair. If $p$ hit all three it
would witness all three overlaps. Thus at least one interval remains.
[Lines 951–992](src/specified_point_three_intervals.miz#L951) rewrite each
coverage clause as $p\notin X\Rightarrow q\in X$. Since a remaining
interval supplies $q\in A$, this proves both inclusions for arbitrary
objects $q$. [Lines 993–1008](src/specified_point_three_intervals.miz#L993)
exclude $p$ from the intersection and substitute equals to rule out $q=p$.

## Saved dependencies

The fixed seven inputs exclude both parent modules. The proof derives
the needed implications locally from the saved definitions.

* [Base #211](https://github.com/aabaa/mizar-evo-base/blob/a3c730d841315ff272c6312db82e4f9b0c843d5c/foundation/src/three_interval_intersection.miz#L138-L144)
  requires all three closed intervals and all three overlaps. Its lines
  6–17, 40–67, 76–81 and 90–101 supply the definitions at local lines
  6–66. Its maximum test and overlap argument at 217–253 and 294–368
  appear at [207–243](src/specified_point_three_intervals.miz#L207) and
  [246–320](src/specified_point_three_intervals.miz#L246).
* [Base #225](https://github.com/aabaa/mizar-evo-base/blob/45463c7701b7fa8b70cfa28bb29f08827c88e3c3/foundation/src/three_interval_hitting.miz#L136-L147)
  supplies lines 75–114 at [69–108](src/specified_point_three_intervals.miz#L69).
  Lines 659–841 and 844–847 give the needed directions of the common-point
  and disjoint-pair arguments at [410–592](src/specified_point_three_intervals.miz#L410)
  and [595–598](src/specified_point_three_intervals.miz#L595). They feed
  [line 880](src/specified_point_three_intervals.miz#L880) and
  [line 933](src/specified_point_three_intervals.miz#L933).

In detail, [lines 412–451](src/specified_point_three_intervals.miz#L412)
apply transitivity through each pair witness. They give $a\le d,c\le b$,
$a\le f,e\le b$ and $c\le f,e\le d$. Together with $a\le b,c\le d,e\le f$,
every lower endpoint lies below every upper endpoint. Totality supplies
the two successive maxima. [Lines 452–592](src/specified_point_three_intervals.miz#L452)
show that $u$ lies in $A$, dominates all three lower endpoints and is
bounded by $b,d,f$. The interval laws therefore make $u$ a common point.

## Comparison record

The first and only locked offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned success, exit 0 and
empty stderr. All seven input hashes and the processor hash stayed fixed.
The structural check counted 187 justifications with a maximum of six atoms.
Module SHA-256 is `751851baac2b7f96d6c9503248f0694d83b3d7590f3f6c098c31b466a2a27bde`.

A separate enumeration on chains of sizes 1 through 8 checked 82,488
ordered triples and 604,056 choices of a triple and prescribed point.
Of 319,176 minimum-two cases, 152,064 had no partner and 79,992 had
multiple partners. The comparison is closed to replay. It grants no
formal admission and changes no pin.
