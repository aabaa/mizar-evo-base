# All pairs hitting three intervals

[TwoDisjointIntervalPartners](src/two_disjoint_interval_partners.miz#L110)
is an original Base candidate for N9M14. Let $I=[a,b]$, $J=[c,d]$ and
$K=[e,f]$ be nonempty closed intervals in a total order on $A$, with $b<c$.
The set of increasing solutions is

$$
S=((I\cap K)\times J)\cup(I\times(J\cap K)).
$$

| Question | Necessary and sufficient condition |
| --- | --- |
| Does a solution exist? | $I\cap K\ne\varnothing$ or $J\cap K\ne\varnothing$ |
| Does every pair in $I\times J$ work? | $I\subseteq K$ or $J\subseteq K$ |

For example, take $I=[0,1]$, $J=[3,4]$, $K=[1,3]$ over the integers.
The solutions are $(0,3),(1,3),(1,4)$. The two products share $(1,3)$.
The missing pair $(0,4)$ illustrates why even meeting both intervals
does not guarantee full coverage.

## Proof

[Closed intervals](src/two_disjoint_interval_partners.miz#L6) have ordered
endpoints in the carrier and an exact membership law for arbitrary objects.
Singletons and $K=I$ or $K=J$ are allowed. The endpoints of $K$ play no
role beyond the stated interval hypothesis.

1. [Across and Separate](src/two_disjoint_interval_partners.miz#L225)
   derive $x\le b<c\le y$ for $x\in I,y\in J$. A reverse inequality
   would give $c\le b$. The diagonal case rules out a shared point.
2. [Split](src/two_disjoint_interval_partners.miz#L291) rewrites coverage
   as membership of the second point in every interval missed by the first.
   Neither point can hit both $I$ and $J$, so the two points must divide
   them. [Orient](src/two_disjoint_interval_partners.miz#L316) eliminates the
   reverse assignment under weak sorting. Every sorted solution is strict.
3. [ProductTest, Sort and Exact](src/two_disjoint_interval_partners.miz#L359)
   recover both input orders and give the displayed union pointwise for
   arbitrary $x,y$. With $x\in I,y\in J$, the remaining clause is
   $x\in K\lor y\in K$. Distributing it gives the two products.
4. [Necessity](src/two_disjoint_interval_partners.miz#L421) opens both
   witnesses of `two_hits`, sorts them and uses whichever hits $K$ to
   witness an intersection. [Sufficiency](src/two_disjoint_interval_partners.miz#L477)
   constructs $(x,c)$ from $x\in I\cap K$ and $(a,y)$ from $y\in J\cap K$.
   Both are sorted and supply the carrier guards for `two_hits`.
5. [Forced](src/two_disjoint_interval_partners.miz#L570) assumes every
   product pair works. If $I\nsubseteq K$, a $y\in J$ outside $K$ would
   force every $x\in I$ into $K$. Hence $J\subseteq K$.
   [Conversely](src/two_disjoint_interval_partners.miz#L610), either
   inclusion supplies the last coverage clause for every pair.

## Prior results and scope

The seven comparison inputs omit both parent modules. The proof derives
the needed implications locally from their saved definitions.

* [Base #225](https://github.com/aabaa/mizar-evo-base/blob/45463c7701b7fa8b70cfa28bb29f08827c88e3c3/foundation/src/three_interval_hitting.miz#L136-L147)
  classifies the minimum number of hits. Its lines 6–40, 48–54 and 95–115
  supply local lines 6–68. Its interval, lower endpoint, intersection and
  two-witness arguments at 249–261, 325–358 and 440–461 appear at
  [136–181](src/two_disjoint_interval_partners.miz#L136) and
  [477–498](src/two_disjoint_interval_partners.miz#L477). Separating $I,J$
  leaves exactly two possible overlaps in its existence criterion.
* [Base #239](https://github.com/aabaa/mizar-evo-base/blob/49adf031e7dabcde67c7f63401850ab6f3262958/foundation/src/specified_point_three_intervals.miz#L119-L144)
  tests a prescribed point and classifies its partners when two hits are
  necessary. Its lines 120–127 define the remainder at
  [70–77](src/two_disjoint_interval_partners.miz#L70). The logical
  equivalence at 956–959 holds without the minimum hypothesis.
  [Lines 297–313](src/two_disjoint_interval_partners.miz#L297) derive it
  and use both disjointness exclusions to force the two assignments.

The pre-comparison search covered the local theorem inventory and related
task descriptions, including N7M04 on uniqueness for a prescribed point
with an existing partner. N9M14 varies both coordinates, includes empty
solution sets and characterizes equality with the whole product.

## Comparison record

The first and only locked offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned success, exit 0
and empty stderr. All seven input hashes and the processor hash stayed
fixed. The structural check counted 112 justifications with at most
six atoms each. Module SHA-256 is
`820e971ea1023ae22a42275e465323db3dfc2fd1bec235da7642886f1187b03b`.

A separate enumeration on chains of sizes 1 through 9 checked 1,928,289
ordered choices over 28,116 eligible triples. There were 5,148 empty,
9,240 proper nonempty and 13,728 full solution sets. The comparison is
closed to replay. Independent review remains pending. This result grants
no formal admission.
