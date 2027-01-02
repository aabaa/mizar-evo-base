# One partner for three prescribed points

[ThreeBoxCommonPartner](src/three_box_common_partner.miz#L245) is an original
Base candidate for N10M02. Let $R,S$ totally order $A,B$, and let $P$ be
their coordinatewise order on $C=A\times B$. Take three nonempty closed
boxes $X_i=[a_i,b_i]_R\times[g_i,h_i]_S$ with empty triple intersection.
A partner of $u$ is a point $q\in C$ such that $\{u,q\}$ hits every box.

For $p,r,s\in C$, **each pair has a common partner if and only if all
three have one common partner**. The [three pair claims](src/three_box_common_partner.miz#L157)
quantify their witnesses separately. The prescribed points may coincide.

Write $M(u)=\{i:u\notin X_i\}$ and $M=M(p)\cup M(r)\cup M(s)$.
The [full set of common partners](src/three_box_common_partner.miz#L1396)
is exactly

$$
\bigcap_{i\in M} X_i.
$$

This identity also holds when there is no solution. Every selected box
must contain the partner since at least one prescribed point misses it.
Every unselected box already contains all three points. The
[empty triple intersection](src/three_box_common_partner.miz#L1367)
ensures $p$ misses some box, so $M$ is nonempty. Thus membership in the
displayed intersection itself implies membership in $C$.

For example, take the integer boxes $[0,1]$, $[1,2]$, $[2,3]$ each
multiplied by $[0,1]$. With $p=(3,0)$, $r=(2,0)$ and $s=(2,1)$, the
three pairs $pr,ps,rs$ can use $(1,0),(1,1),(0,0)$ respectively.
Only the first two boxes are selected. Their intersection gives both
common partners $(1,0)$ and $(1,1)$.

## Proof and use of established results

Both published sources matched their successful comparison inputs byte
for byte. The seven-file comparison includes one candidate module.
It derives the needed parent results locally from the same definitions.

1. [Base #267, CommonBoxPartner](https://github.com/aabaa/mizar-evo-base/blob/b6e678cb05ffa48f0a2fc157f651b54b5106a56d/foundation/src/common_box_partner.miz#L222-L232)
   uses the same orders, three ordered boxes and empty triple intersection.
   Each point pair belongs to the same product carrier. The module preserves
   20 definitions from #267. [Necessary](src/three_box_common_partner.miz#L1134)
   and [Two](src/three_box_common_partner.miz#L1275) use its lines 1148–1166
   and 1388–1466. If a pair has a partner, every disjoint box pair has
   one member containing both prescribed points. Otherwise the partner
   would lie in both disjoint boxes. [Three applications](src/three_box_common_partner.miz#L1627)
   give this test for $pr,ps,rs$.
2. [Combine](src/three_box_common_partner.miz#L1154) turns these tests into
   pairwise overlap on $M$. Pick a prescribed point missing each of two
   selected boxes. If the points differ, use their pair. If they coincide,
   use any pair including that point. Neither box contains both members
   of the chosen pair, so the boxes meet. The proof handles misses by $s$
   on either side or both, then applies this argument to
   [all three box pairs](src/three_box_common_partner.miz#L1663).
3. [Base #234, ProductThreeIntervals](https://github.com/aabaa/mizar-evo-base/blob/11fcc072c8e8ef630ec3cbda54ecec858b80f2b2/foundation/src/product_three_intervals.miz#L233-L245)
   requires pairwise overlap throughout its family. Here that hypothesis
   holds on $M$ only. The module preserves 11 definitions shared with #267.
   [Cuts](src/three_box_common_partner.miz#L784) factors the actual product
   intervals. [Project](src/three_box_common_partner.miz#L1042) extracts two
   side witnesses from each selected overlap. The order laws and
   [Cross](src/three_box_common_partner.miz#L297) reproduce #234 lines
   249–267 and 402–476. In the [selected family](src/three_box_common_partner.miz#L421)
   argument adapted from #267, these inequalities put the greatest selected
   lower endpoint below every selected upper endpoint. Ordered endpoints
   and reflexivity handle its own side, including a singleton family.
   Only the two factor orders need totality.
4. [Horizontal](src/three_box_common_partner.miz#L1756) and
   [Vertical](src/three_box_common_partner.miz#L1807) use the same selection
   of whole boxes. Their maximizing indices may differ. The proof
   [assembles one witness](src/three_box_common_partner.miz#L1859)
   $q=(\max_{i\in M}a_i,\max_{i\in M}g_i)$, then uses the exact
   intersection identity. [Conversely](src/three_box_common_partner.miz#L1953),
   the same $q$ witnesses each pair claim.

## Local comparison

The sole locked offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned exit 0, success true
and empty stderr. All seven input hashes and the executable hash stayed
unchanged. Module SHA-256 is
`4dfcc439649f8e68b64aa9b7014d023bb86d58591277154689e8dcfb93786a32`.
Both static checks gave a maximum of six atoms across 372 justifications.
The verifier emitted no runtime atom trace.

Supplementary enumeration on products of chains of sizes one through
three checked 28,324,776 ordered prescriptions on 45,612 eligible triples.
There were 1,064,856 successes, including 69,984 where the pairs had
different partner sets. An initial supplementary check mistakenly expected
examples with exactly two successful pairs. Those two pairs share a point,
which forces the same side of every disjoint box pair in #267. The third
pair therefore succeeds as well. The corrected enumeration checked this
before the sole comparison.

The comparison is closed to replay. Independent review and admission
remain pending.
