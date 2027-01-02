# Prescribing a point for three closed boxes

[SpecifiedPointThreeBoxes](src/specified_point_three_boxes.miz#L164) is an
original Base design candidate for [owner N7M07, item 7](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8295957840).

Let $R,S$ totally order $A,B$ respectively. The supplied order $P$ on
$A\times B$ compares coordinates. Let $X,Y,Z$ be three nonempty closed
boxes with ordered endpoints, and fix $p\in A\times B$. **There exists
$q\in A\times B$ such that $\{p,q\}$ hits all three boxes iff every
disjoint pair has at least one member containing $p$.** Boxes may repeat
and $q$ may equal $p$.

## Which points work?

Write the boxes as $X_i=I_i\times U_i$ and put
$M(p)=\{i\in\{1,2,3\}\mid p\notin X_i\}$. The theorem also characterizes
every partner, including when there are none. Their set is

$$
\left(\bigcap_{i\in M(p)} I_i\right)
\times
\left(\bigcap_{i\in M(p)} U_i\right).
$$

An empty intersection gives the full carrier of that axis. The
[guards](src/specified_point_three_boxes.miz#L142) on both axes use the
same whole-box test. For example, take $p=(0,0)$ on two copies of
$\{0,1\}$ and singleton boxes at $(0,1),(1,0),(0,0)$. Separate projection
tests would accept $(1,1)$. In fact $p$ misses the first two boxes and
they are disjoint. Both coordinate restrictions from each of them apply.

[Lines 1845–1863](src/specified_point_three_boxes.miz#L1845) place
$q=(x,y)$ in the product and rewrite coverage as membership in every
missed box. [Lines 1864–1902](src/specified_point_three_boxes.miz#L1864)
split each such implication using the proved product identity for that box.
[Lines 1903–1963](src/specified_point_three_boxes.miz#L1903) collect the
constraints by axis and conversely recombine both sides for each box.

## How the partner is obtained

For necessity, if $p$ misses both members of a pair, coverage puts $q$
in both. [Share](src/specified_point_three_boxes.miz#L628) witnesses
their intersection. [Lines 1311–1358](src/specified_point_three_boxes.miz#L1311)
apply this to all three pairs.

For sufficiency, [lines 1374–1388](src/specified_point_three_boxes.miz#L1374)
extract the three implications of the test. Each possible pair of missed
boxes must intersect. [UsePoint](src/specified_point_three_boxes.miz#L1361)
requires both carrier membership and coverage.

| Boxes missed by $p$ | Witness for $q$ | Inference |
| --- | --- | --- |
| Zero | $p$ | [1391–1403](src/specified_point_three_boxes.miz#L1391) use the given product membership. |
| One | The lower corner of that box | [643–678](src/specified_point_three_boxes.miz#L643) use reflexivity and the endpoint guards. [1169–1221](src/specified_point_three_boxes.miz#L1169) pair the endpoints. [1407–1486](src/specified_point_three_boxes.miz#L1407) choose $(a,g)$, $(c,i)$ or $(e,k)$. |
| Two | A point of the missed pair's intersection | [1490–1611](src/specified_point_three_boxes.miz#L1490) open each possible overlap, use a box law for the carrier, and retain the third hit by $p$. |
| Three | A common point of the three boxes | [1616–1621](src/specified_point_three_boxes.miz#L1616) use all three misses to derive pairwise overlap. [1623–1826](src/specified_point_three_boxes.miz#L1623) construct and use the common point. |

[Lines 1829–1841](src/specified_point_three_boxes.miz#L1829) combine the
cases. For example, when $p\in X$, the only pair test needed is for $Y,Z$.
The three-box argument applies only when all three membership tests fail.

## Use of earlier Base work

The published modules matched their respective saved successful inputs
byte for byte. The isolated comparison has room for one candidate module.
It derives the required implications locally from the parent definitions.

* [Base #234, ProductThreeIntervals](https://github.com/aabaa/mizar-evo-base/blob/11fcc072c8e8ef630ec3cbda54ecec858b80f2b2/foundation/src/product_three_intervals.miz#L233-L245)
  assumes two total orders, the supplied product order, three ordered boxes
  **and** pairwise intersection. Its product law, interval cuts and
  [box definition](src/specified_point_three_boxes.miz#L93) are unchanged.
  Parent lines 1205–1560 and 1640–1770 supply the product and intersection
  arguments at [680–1035](src/specified_point_three_boxes.miz#L680) and
  [1037–1167](src/specified_point_three_boxes.miz#L1037). In particular,
  [1228–1278](src/specified_point_three_boxes.miz#L1228) derive the six
  closed sides and three factorizations without any overlap premise.
  The proof specializes parent lines 2013–2223 to nonemptiness. Lines
  1645, 1669 and 1693 project the three overlaps. Lines 1733 and 1772
  obtain points on the two common sides. Line 1795 uses the triple
  product identity and the pairing direction of
  [BoxTest](src/specified_point_three_boxes.miz#L946). Line 1826 opens
  that intersection for the partner.
* [Base #239, SpecifiedPointThreeIntervals](https://github.com/aabaa/mizar-evo-base/blob/49adf031e7dabcde67c7f63401850ab6f3262958/foundation/src/specified_point_three_intervals.miz#L138-L144)
  assumes one total order, three nonempty closed intervals and a prescribed
  carrier point. Its additional distinctness claim assumes minimum two.
  Here totality is used only on the factors. Parent lines 146–341 and
  357–592 supply the [axis proof](src/specified_point_three_boxes.miz#L180).
  Lines 456, 469 and 482 use transitivity through each overlap witness.
  Every lower endpoint is below every upper endpoint, so the maximum
  of the three lower endpoints belongs to all three intervals
  [at lines 484–625](src/specified_point_three_boxes.miz#L484).
  Parent lines 604–925 supply the coverage and case arguments above.
  The [remainder equivalence at parent lines 956–959](https://github.com/aabaa/mizar-evo-base/blob/49adf031e7dabcde67c7f63401850ab6f3262958/foundation/src/specified_point_three_intervals.miz#L956-L959)
  uses only the definitions, so line 1862 derives it for whole boxes
  without a minimum-two assumption.

## Comparison record

The sole locked offline comparison on Base
**966bd357269e7e20ad62211fa444f634ef034749** with processor
**b909a5faba5cb31877c17e0d6f6359db3972eb55** returned success, raw exit 0
and empty stderr. All seven input hashes and the processor hash stayed
fixed. Two static checks covered all 372 justifications with maximum six
atoms. The source SHA-256 is
**924362c4d7c908412f007f1f94ff1012849525df2f9459eb36a85bc867307321**.

Supplemental enumeration on chains of sizes 1 through 3 on each axis
covered 59,536 ordered triples, 494,209 prescribed-point cases and
4,214,809 partner tests. It found 123,840 false existence predictions
from using different missed sets on the two axes. The general result
rests on the proof above. The comparison is closed to replay. Independent
review and formal admission remain open.
