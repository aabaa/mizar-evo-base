# Three closed intervals in a product order

[ProductThreeIntervals](src/product_three_intervals.miz#L233) addresses
[owner #39, N5M11](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8293268265).
This original Base draft passed its sole local comparison. Formal admission remains open.

## Intersection and omission

Let $A$ and $B$ be totally ordered by $R$ and $S$. The supplied relation $P$
is bounded by the square of $A\times B$ and compares both coordinates.
For instance, $(0,1)$ and $(1,0)$ are incomparable in the product of two
two-point chains. Only the factors use totality.

Write $X_i=[(a_i,g_i),(b_i,h_i)]_P$ for three intervals with ordered
endpoints. Let $I_i=[a_i,b_i]_R$ and $U_i=[g_i,h_i]_S$.
[ordered_box](src/product_three_intervals.miz#L204) names these three cuts
by their defining terms. Assume each pair of product intervals has a common
point. This implies individual nonemptiness and permits a different witness
for each pair.

For $E=\{1,2\}$ or $\{1,2,3\}$ put

$$
p_E=\max_{i\in E}a_i,\quad q_E=\min_{i\in E}b_i,\quad
r_E=\max_{i\in E}g_i,\quad s_E=\min_{i\in E}h_i.
$$

Then $p_E\le_R q_E$, $r_E\le_S s_E$ and

$$
\varnothing\ne\bigcap_{i\in E} X_i
=[p_E,q_E]_R\times[r_E,s_E]_S
=[(p_E,r_E),(q_E,s_E)]_P.
$$

The [two recoveries](src/product_three_intervals.miz#L241) supply the
maxima, minima and exact interval laws, including endpoint membership.
The [common box](src/product_three_intervals.miz#L220) identifies the
triple intersection with the product cut at those bounds and asserts
that it has a point. Neither corner has to come from a single input box.

Choose any interval to omit and label it $X_3$. With $F=\{1,2\}$,

$$
X_1\cap X_2\cap X_3=X_1\cap X_2
\iff \{p_F,q_F\}\subseteq I_3\ \land\ \{r_F,s_F\}\subseteq U_3.
$$

The [endpoint test](src/product_three_intervals.miz#L170) ranges over
every exact span of the retained intersection on that axis.
[recovered](src/product_three_intervals.miz#L152) supplies one, even for
a singleton. Testing the triple's own endpoints would always succeed.

## Proof and source use

The isolated input contains neither parent module. The proof derives the
needed clauses locally using the saved Base definitions. Both published
sources matched their respective successful comparison inputs byte for byte.

* [#138 ProductOrderIntervals](https://github.com/aabaa/mizar-evo-base/blob/cfef7fd5d385d102520f6b4af79939883892174f/foundation/src/product_order_intervals.miz#L45)
  assumes partial orders on both carriers, the supplied product law and
  carrier endpoints. [Lines 6–49](src/product_three_intervals.miz#L6)
  preserve its order, cut and point definitions. [Axis](src/product_three_intervals.miz#L248)
  extracts partial order from total order. The ordered endpoints include
  carrier membership. [Cuts](src/product_three_intervals.miz#L1220)
  uses both product comparisons and decodes arbitrary members, without
  needing the endpoint guards for the rectangle identity.
  [SplitBox](src/product_three_intervals.miz#L1526) applies that identity
  [three times](src/product_three_intervals.miz#L1958).
  [Intersect](src/product_three_intervals.miz#L1641) distributes intersection
  over rectangles. [BoxTest](src/product_three_intervals.miz#L1423) projects
  the [three overlaps](src/product_three_intervals.miz#L2013) and pairs
  new witnesses in [AssembleBox](src/product_three_intervals.miz#L1585),
  where Cuts also recovers the product interval from the axis spans.
* [#211 ThreeIntervalIntersection](https://github.com/aabaa/mizar-evo-base/blob/a3c730d841315ff272c6312db82e4f9b0c843d5c/foundation/src/three_interval_intersection.miz#L138)
  assumes a total order, three exact closed intervals with ordered endpoints
  and three pairwise overlaps. Its 18 definitions are preserved at
  [lines 6–10](src/product_three_intervals.miz#L6) and
  [37–161](src/product_three_intervals.miz#L37).
  [ReadCut](src/product_three_intervals.miz#L1509) supplies its interval law.
  [Cross](src/product_three_intervals.miz#L416) and [Meet](src/product_three_intervals.miz#L480)
  give the retained span. The two other overlaps put the retained lower
  bound below the omitted upper bound and conversely for the other ends
  [at lines 1097–1129](src/product_three_intervals.miz#L1097).
  [Find](src/product_three_intervals.miz#L871) keeps the new lower endpoint
  as a witness. [Delete](src/product_three_intervals.miz#L688) uses guarded
  enclosure to turn endpoint membership into equality.
  [Check](src/product_three_intervals.miz#L1143) applies the test to arbitrary
  spans and back to the chosen bounds. The proof applies this strengthened
  result [horizontally](src/product_three_intervals.miz#L2086) and
  [vertically](src/product_three_intervals.miz#L2139).

For necessity let $L\times M$ be the retained rectangle and $N\times O$
the full one. Given $x\in L$, [choose $y\in M$](src/product_three_intervals.miz#L1814).
Equality sends $(x,y)$ into $N\times O$, so $x\in N$.
[Choose $x\in L$](src/product_three_intervals.miz#L1834) for the other
inclusion $M\subseteq O$. [Cancel](src/product_three_intervals.miz#L1857)
also projects in reverse. The [retained and full witnesses](src/product_three_intervals.miz#L2192)
come from the first overlap and the two axis recoveries respectively.
Without the other coordinate a product with an empty side could hide
a change. For sufficiency the two endpoint tests give equal factors,
hence equal rectangles. [Removal](src/product_three_intervals.miz#L2225)
combines both directions.

## Comparison record

Base `966bd357269e7e20ad62211fa444f634ef034749` and processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` were fixed.
The sole locked, offline verification exited 0 with success true and
empty stderr. The executable and all seven input hashes were unchanged.
Module SHA-256 is `e444960ab6328b201f49ca9b4a284f0696cd359084ec7de9349a8d42e272ec5f`.

The static screen covered 411 justifications with a maximum estimate
of six atoms. No runtime atom trace was emitted. A supplementary enumeration
on all products of chains of sizes one through four found 313,600 pairwise
overlapping ordered triples among 1,547,536. All 940,800 omission tests
agreed, with 499,392 unchanged. The saved comparison is closed to replay.
