# When is the partner for three closed boxes unique?

[ThreeBoxPartnerUniqueness](src/three_box_partner_uniqueness.miz#L303)
is an original Base candidate for [owner item 7, N8M07](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8297347272).

Let $R,S$ totally order $A,B$, with the supplied coordinatewise order $P$
on $A\times B$. Let the three nonempty closed boxes
$X_i=[a_i,b_i]_R\times[g_i,h_i]_S$ have no common point. Fix
$p\in A\times B$ with at least one partner, meaning a point $q$ for which
each box contains $p$ or $q$.

Use **one index set** $M=\{i:p\notin X_i\}$ for all four extrema.

$$
u=\max_{i\in M} a_i,\quad v=\min_{i\in M} b_i,\qquad
r=\max_{i\in M} g_i,\quad s=\min_{i\in M} h_i.
$$

The partners form $[u,v]_R\times[r,s]_S$. **The partner is unique iff
$u=v$ and $r=s$.** The [corner conclusion](src/three_box_partner_uniqueness.miz#L286)
gives two partners $(u,r)$ and $(v,s)$. If only the horizontal bounds
coincide they are $(u,r)$ and $(u,s)$ with $r<_S s$. If only the vertical
bounds coincide they are $(u,r)$ and $(v,r)$ with $u<_R v$. They also
differ when both inequalities are strict. No intervening point is needed.

For example, on $\{0,1\}^2$ take $p=(0,0)$, $X=\{(0,0)\}$,
$Y=\{(0,1)\}$ and $Z=\{0\}\times[0,1]$. Only $Y$ is missed. Its
horizontal side forces $x=0$ even though $p$ already has that coordinate.
Testing each projection separately would also allow $(1,1)$. All three
horizontal sides share $0$.

## Derivation from the two saved Base sources

Both published modules matched the inputs of their successful comparisons
byte for byte. The isolated seven files allow one candidate module.
The applicable arguments are derived locally from the definitions.

### [Base #250, SpecifiedPointThreeBoxes](https://github.com/aabaa/mizar-evo-base/blob/e94781078bbf181925cda4fea1d204438f9b8087/foundation/src/specified_point_three_boxes.miz#L164-L176)

The two total orders, product order, three ordered cuts and carrier
point are exactly its hypotheses. The supplied partner allows us to
use its pointwise conclusion directly in the argument. There is no
need to impose a separate disjoint-pair test.

* Parent lines 7–35 and 93–100 define the product order, interval and
  ordered box. The [box data](src/three_box_partner_uniqueness.miz#L121)
  include ordered carrier endpoints on each side. Reflexivity puts the
  lower corner in the box. Parent lines 680–895, 983–1035 and 1223–1278
  give [1282–1497](src/three_box_partner_uniqueness.miz#L1282),
  [1499–1551](src/three_box_partner_uniqueness.miz#L1499) and
  [1553–1608](src/three_box_partner_uniqueness.miz#L1553). They prove
  the six side laws and the identities $X=I\times U$, $Y=J\times V$,
  $Z=K\times W$ by splitting both product comparisons.
* Parent lines 103–121 and 133–154 supply coverage and the
  [whole-box guards](src/three_box_partner_uniqueness.miz#L161).
  Parent lines 1845–1964 give [Candidates](src/three_box_partner_uniqueness.miz#L1660).
  Line 1677 rewrites coverage as membership in every missed box.
  Lines 1746 and 1776 split and recombine the three guarded memberships.
  [PairTest](src/three_box_partner_uniqueness.miz#L1781) expresses this
  equivalence with the carrier guard included in partnerhood.
* [Lines 1623–1657](src/three_box_partner_uniqueness.miz#L1623) exclude
  zero misses because $p$ would be common, and three because its partner
  would be common. [Lines 2069–2101](src/three_box_partner_uniqueness.miz#L2069)
  unpack that partner. Lines 2103–2141 and 2143–2181 use its two
  coordinates with identical $X,Y,Z,p$ guards in the axis lemma.

### [Base #247, TwoPointIntervalPartnerUniqueness](https://github.com/aabaa/mizar-evo-base/blob/f41adb069b492fb6a8c2ff6ce12c72553e42c6fe/foundation/src/two_point_interval_partner_uniqueness.miz#L225-L233)

Its full theorem assumes minimum hitting number two for the intervals
on one chain. Either projection here may have a common point. The
[axis lemma](src/three_box_partner_uniqueness.miz#L317) takes only a total
order, three closed sides and [a feasible selection](src/three_box_partner_uniqueness.miz#L191)
from the whole boxes. The coordinate $t$ lies in every selected side.

* Parent lines 32–101 give the endpoint, larger, smaller, closed side
  and binary choice definitions. The body of `picks` is unchanged and
  its visibility is public here because it occurs in the result.
  [Lines 201–223](src/three_box_partner_uniqueness.miz#L201) encode
  the attained extrema. The single cases at lines 998, 1031, 1064
  take the selected side's own endpoints. The pair cases at lines
  1097, 1142, 1187 identify the selected intersection and apply
  [Two](src/three_box_partner_uniqueness.miz#L857). Line 1231 exhausts
  all six patterns, including repeated boxes.
* Parent lines 235–248 and 256–671 supply local lines 319–332 and
  [336–751](src/three_box_partner_uniqueness.miz#L336). For a selected
  pair $[g,h],[i,j]$, line 893 uses $t$ as the overlap witness.
  Line 903 uses transitivity through it to derive $g\le j$ and
  $i\le h$. Lines 923 and 943 obtain attained $L=\max(g,i)$ and
  $H=\min(h,j)$ by totality. Lines 964–966 apply
  [Meet](src/three_box_partner_uniqueness.miz#L547), as in parent
  lines 1128–1201. The cross inequalities and ordered ends give
  $L\le H$. MaxTest and MinTest combine both lower tests and both upper
  tests in either direction. [Describe](src/three_box_partner_uniqueness.miz#L771)
  transfers the closed interval law to the selection and tests both
  endpoints by reflexivity at lines 820 and 832.
* Parent lines 150–164 define partnerhood and uniqueness, used here
  on the product. The endpoint tests and antisymmetry in parent lines
  978–1061 apply through [Collapse](src/three_box_partner_uniqueness.miz#L1237)
  and [Combine](src/three_box_partner_uniqueness.miz#L1790).
  Lines 1836 and 1862 use PairTest for the corners. Ordered-pair
  injectivity gives separation and necessity at lines 1866–1888.
  Conversely, lines 1895–1966 decode an arbitrary partner, use PairTest
  at line 1926 and apply Collapse at lines 1943 and 1960. Every partner
  equals $(u,r)$. The supplied existence and equality give uniqueness.
  [Join](src/three_box_partner_uniqueness.miz#L1998) retains the same four
  witnesses for both spans and both corners at lines 2044–2056.

## Comparison record

The sole locked offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` succeeded with raw exit 0
and empty stderr. All seven inputs and the processor hash stayed fixed.
Both static screens covered 382 justifications with maximum six atoms.
The module SHA-256 is
`6063554b40ebe27f0f1139cd8fd30d411902913741c4a639f2b9a1850dc0387a`.

Supplementary enumeration on chains of sizes 1 through 3 checked 59,536
ordered triples. Of 138,360 eligible prescriptions, 73,728 had a unique
partner, 28,620 had only a horizontal gap, 28,620 only a vertical gap
and 7,392 both gaps. Separate projection guards gave the wrong uniqueness
answer in 29,544 cases. The comparison is closed to replay. Independent
review and formal admission remain pending.
