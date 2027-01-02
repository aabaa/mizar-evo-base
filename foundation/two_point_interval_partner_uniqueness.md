# When is the partner of a prescribed point unique?

[TwoPointIntervalPartnerUniqueness](src/two_point_interval_partner_uniqueness.miz#L225)
is a Base design candidate for [N7M04, item 4](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8295957840).

Let $I=[a,b]$, $J=[c,d]$, $K=[e,f]$ be three nonempty closed intervals in
a total order on $A$. Repetitions are allowed. Assume the minimum number
of points hitting all three is two. Fix $p\in A$ with at least one partner,
meaning a $q\in A$ such that every interval contains $p$ or $q$.

Let $M$ consist of the intervals missed by $p$. For $X=[l_X,r_X]$ set

$$
L=\max_{X\in M} l_X,\qquad R=\min_{X\in M} r_X.
$$

**All partners form $[L,R]$ and differ from $p$.** Moreover,

$$
\text{there is exactly one partner}
\iff L=R
\iff \exists X,Y\in M\quad l_X=r_Y.
$$

The last test allows $X=Y$. For example, with $p=0$ and intervals
$[0,0],[1,3],[2,4]$ on the integers, the partners are $2$ and $3$.
They are adjacent. The singleton hit by $p$ contributes no endpoint to
the test. Changing $[1,3]$ to $[1,2]$ leaves only $2$ by cross equality.
Changing it instead to $[3,3]$ leaves only $3$ by same-interval equality.

## Why the six cases suffice

The [hypotheses](src/two_point_interval_partner_uniqueness.miz#L225) use
`two_hits` and the negation of `one_hit` from #239. The supplied partner
already witnesses the upper bound of two with $p$.
[NoTriple, Miss and Hit](src/two_point_interval_partner_uniqueness.miz#L825)
use the lower bound. If $p$ hit all three, it would be a common point.
If it missed all three, its partner would be a common point. Hence
exactly one or two indexed intervals remain.

In the source, `R` denotes the order relation and `u,v` denote $L,R$.
[The case predicates](src/two_point_interval_partner_uniqueness.miz#L199)
select the corresponding row by the three membership tests on $p$.

| Missed | $L$ | $R$ | Proof |
| --- | --- | --- | --- |
| $I$ | $a$ | $b$ | [OnlyI](src/two_point_interval_partner_uniqueness.miz#L1240) |
| $J$ | $c$ | $d$ | [OnlyJ](src/two_point_interval_partner_uniqueness.miz#L1259) |
| $K$ | $e$ | $f$ | [OnlyK](src/two_point_interval_partner_uniqueness.miz#L1278) |
| $I,J$ | $\max(a,c)$ | $\min(b,d)$ | [OnlyIJ](src/two_point_interval_partner_uniqueness.miz#L1302) |
| $I,K$ | $\max(a,e)$ | $\min(b,f)$ | [OnlyIK](src/two_point_interval_partner_uniqueness.miz#L1321) |
| $J,K$ | $\max(c,e)$ | $\min(d,f)$ | [OnlyJK](src/two_point_interval_partner_uniqueness.miz#L1340) |

## Inferences from the supplied proofs

The isolated seven inputs exclude both parent modules. The following
steps are derived locally using their saved definitions. Both published
sources matched the respective passing inputs byte for byte.

* [Base #239, lines 138–144](https://github.com/aabaa/mizar-evo-base/blob/49adf031e7dabcde67c7f63401850ab6f3262958/foundation/src/specified_point_three_intervals.miz#L138-L144)
  assumes a total order, the three closed interval laws with ordered
  carrier endpoints, and $p\in A$. Its exact-partners clause assumes
  minimum two. Parent lines 83–109 and 119–137 supply local lines 104–149.
  [Every](src/two_point_interval_partner_uniqueness.miz#L862) uses parent
  lines 951–1007. Each coverage clause is equivalent to requiring
  membership when $p$ misses that interval. A miss supplies carrier
  membership and excludes $p$. [Partners](src/two_point_interval_partner_uniqueness.miz#L923)
  specializes this at line 930. Lines 962–972 use it for both inclusions
  of the partner interval. Lines 1082–1095 use the supplied partner to
  witness nonemptiness of the remaining intersection.
* [Base #211, lines 138–144](https://github.com/aabaa/mizar-evo-base/blob/a3c730d841315ff272c6312db82e4f9b0c843d5c/foundation/src/three_interval_intersection.miz#L138-L144)
  requires three pairwise overlaps for its full conclusion. Here only
  the binary step applies. Parent lines 6–18 and 33–116 supply local
  lines 6–102. Parent lines 161–577 give [Choices through Meet](src/two_point_interval_partner_uniqueness.miz#L256).
  For missed $[g,h],[i,j]$, [lines 1119–1135](src/two_point_interval_partner_uniqueness.miz#L1119)
  apply Overlap and Cross. Transitivity through the partner gives
  $g\le j$ and $i\le h$. Together with $g\le h$ and $i\le j$ these give
  $L\le R$. Totality supplies attained extrema at lines 1153 and 1173.
  [Meet](src/two_point_interval_partner_uniqueness.miz#L467) combines
  the two lower tests and the two upper tests in both directions.
  Lines 1194–1209 use this closed intersection as the partner interval.

[Forced](src/two_point_interval_partner_uniqueness.miz#L978) tests the
partner law at both endpoints. Uniqueness forces them equal even in a
discrete order. Conversely [Singleton](src/two_point_interval_partner_uniqueness.miz#L1016)
uses antisymmetry to identify every partner with $L$.

With one miss, equality is exactly the singleton test for that interval.
With two, [Coincidence](src/two_point_interval_partner_uniqueness.miz#L691)
uses attainment to get one of $g=h$, $g=j$, $i=h$, $i=j$ from $L=R$.
Conversely any such equality gives $R\le r_Y=l_X\le L$. Antisymmetry
with $L\le R$ proves equality. [Lines 1211–1235](src/two_point_interval_partner_uniqueness.miz#L1211)
attach this equivalence to the same two witnesses as the partner law.

## Comparison record

The sole locked offline comparison returned success, exit 0 and empty
stderr. Base was `966bd357269e7e20ad62211fa444f634ef034749`, processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. The processor and all seven
input hashes stayed unchanged. The structural screen counted 239
justifications with a maximum of six atoms. Module SHA-256
`969eff517044c9ab1c3c91a2d08b28a62b527a43606ff8a87ae2c33e0c1a5126`.

Direct enumeration on chains of sizes 1 through 8 examined 82,488
ordered triples and 604,056 prescribed-point cases. Of 167,112 cases
meeting all premises, 87,120 had a unique partner and 79,992 had several.
The latter included 45,792 with adjacent bounds. This comparison is
closed. No replay, formal admission, pin change or merge.
