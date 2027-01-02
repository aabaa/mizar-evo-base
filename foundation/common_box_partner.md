# A common partner for two prescribed points

[CommonBoxPartner](src/common_box_partner.miz#L222) is an original Base
candidate for N9M04 in the owner's ninth batch.

Let $R,S$ totally order $A,B$ and let $P$ be the coordinatewise order
on $A\times B$. Take three nonempty closed boxes
$X_i=[a_i,b_i]_R\times[g_i,h_i]_S$ with empty triple intersection.
For any $p,r\in A\times B$, one point $q$ makes both $\{p,q\}$ and
$\{r,q\}$ hit every box **iff every disjoint pair of boxes has a member
containing both $p$ and $r$**.

The points may coincide. To see why two separate partners do not suffice,
take the boxes $\{0\}\times\{0\}$, $\{1\}\times\{0\}$ and
$[0,1]\times\{0\}$ on two two-point chains. With $p=(0,0)$ and $r=(1,0)$
each can partner the other. A shared partner would have to lie in both
singletons.

## Proof

Select indices by [whole-box membership](src/common_box_partner.miz#L134).

$$
M=\{i:p\notin X_i\}\cup\{i:r\notin X_i\}.
$$

The [empty triple intersection](src/common_box_partner.miz#L1362)
ensures $p$ misses a box, so $M$ is nonempty. A shared partner must
belong to every selected box. Thus any two selected boxes meet at $q$.
[This proves necessity](src/common_box_partner.miz#L1386), since an
unselected box contains both prescribed points.

Conversely, the [disjoint-pair test](src/common_box_partner.miz#L141)
forces overlap for each pair in $M$. The [intersection argument](src/common_box_partner.miz#L235)
on the two axes gives the witness

$$
q=\left(\max_{i\in M} a_i,\;\max_{i\in M} g_i\right).
$$

For example, let $a_j$ be the selected maximum on the first axis.
It belongs to its own interval. For every other selected $i$, an
overlap witness gives $a_j\le_R b_i$ by transitivity, and maximality
gives $a_i\le_R a_j$. The second coordinate works the same way.
The two maximizing indices may differ. [PairTest](src/common_box_partner.miz#L1348)
then gives both hitting statements for this one point. The construction
allows singleton sides, ties and repeated boxes.

## Exact sources and hypothesis checks

Both published sources matched their saved successful inputs byte for
byte. The seven-file comparison has room for one candidate module.
It derives the applicable parts of both proofs locally.

* [#260, ThreeBoxPartnerUniqueness](https://github.com/aabaa/mizar-evo-base/blob/c821c4ee562c35cbdc2e429559fd55671bb3ad48/foundation/src/three_box_partner_uniqueness.miz#L303-L313)
  assumes an existing partner for its prescribed point. Its uniqueness
  conclusion cannot supply existence here. The proof keeps 16 definitions
  from that source. Parent lines 1282–1551 and 1553–1608 give the
  [cut factorization](src/common_box_partner.miz#L780) and the
  [three instances](src/common_box_partner.miz#L1168). The ordered carrier
  endpoints in each box definition guarantee nonemptiness by reflexivity.
  Parent lines 1660–1786 give [Candidates](src/common_box_partner.miz#L1227)
  and PairTest with the prescribed point now universally bound. Their
  proofs need only the box identities and carrier coordinates. The
  [joint side condition](src/common_box_partner.miz#L380) supplies both
  sets of guards. [PartnerP](src/common_box_partner.miz#L1626) and
  [PartnerR](src/common_box_partner.miz#L1640) use PairTest to justify
  the [single existential witness](src/common_box_partner.miz#L1654).
* [#234, ProductThreeIntervals](https://github.com/aabaa/mizar-evo-base/blob/11fcc072c8e8ef630ec3cbda54ecec858b80f2b2/foundation/src/product_three_intervals.miz#L233-L245)
  assumes all three pairwise overlaps. Here only selected pairs have
  that guarantee. We keep 11 definitions from #234, ten shared with
  #260. [Restrict](src/common_box_partner.miz#L1115) converts each test
  into a guarded overlap and [Project](src/common_box_partner.miz#L1053)
  extracts the two side witnesses directly, as in parent lines 2013–2084.
  Parent lines 249–267 and 402–476 supply the order laws and
  [Cross](src/common_box_partner.miz#L270). Its two inequalities enter
  [each selected pair](src/common_box_partner.miz#L504). For existence
  only the greatest lower endpoint is needed. [BeforeDef](src/common_box_partner.miz#L187)
  puts unselected indices below selected ones. Totality and transitivity
  give the [three possible maxima](src/common_box_partner.miz#L575).
  [Horizontal](src/common_box_partner.miz#L1511) and
  [Vertical](src/common_box_partner.miz#L1562) both use $M$. Neither
  requires product totality or any restriction on the hitting number
  of a projection.

## Comparison record

The sole locked offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned exit 0, success true
and empty stderr. All seven files and the executable retained their hashes.
Two static checks covered 301 justifications with maximum six atoms.
The verifier emitted no runtime atom trace. Module SHA-256 is
`9745d37f8d6f00fe19a4363a4b2373d4263a6caadafcd5f17e9e8e4f8fafeaad`.

Supplementary enumeration on all products of chains of sizes one through
three checked 3,256,368 ordered prescriptions on 45,612 eligible triples.
335,256 admitted a common partner. In 252,864 other cases both points had
individual partners. The comparison is closed to replay. Independent
review and formal admission remain pending.
