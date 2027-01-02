# One candidate for all points lost on intersection

[CommonCofinalOnePointRepair](src/common_cofinal_one_point_repair.miz#L142)
is an original Base result for N10M08. It extends the one-loss case of
[Base #265](https://github.com/aabaa/mizar-evo-base/pull/265) to any
supplied set of lost points.

Let $R,S$ be partial orders on $A$ agreeing on comparability of distinct
points. Assume $C\subseteq U\subseteq A$, that $C$ is an $R$-antichain
and that $C$ is cofinal in $U$ for both orders. Fix $V\subseteq U$.
A supplement $H\subseteq C\setminus V$ succeeds if
$C\cap(V\cup H)$ is cofinal in $V\cup H$ for each order.

Take successful supplements $D,E$ of this same $V$. Write $I=D\cap E$,
$B=D\setminus E$ and $P(x)=\{c\in C:xRc\lor cRx\}$. Supply precisely

$$
W=\{x\in V:P(x)\cap V=\varnothing\text{ and }P(x)\cap I=\varnothing\}.
$$

For every $c\in C\setminus V$, including candidates outside $D\cup E$,

$$
I\cup\{c\}\text{ succeeds}\quad\Longleftrightarrow\quad
\forall x\in W,\ c\in P(x).
$$

For each $x\in W$ its D-side witness set $B_x=P(x)\cap D$ is nonempty
and equals $P(x)\cap B$. A repair exists in $B$ exactly when
$\bigcap_{x\in W}B_x$ is nonempty. The proof expresses this intersection
[pointwise](src/common_cofinal_one_point_repair.miz#L120) inside $B$.
Its members are the $c\in B$ comparable to every $x\in W$.
If $W$ is empty the intersection is $B$ and $I$ already succeeds.
If $W$ is nonempty, comparability to any one of its points rules out
$c\in I$.

## Individual witnesses can disagree

Use the same order twice on $A=U=\{p,q,d,f,e\}$ with just the strict
pairs $p<d$, $q<f$, $p<e$, $q<e$. Let $C=\{d,f,e\}$, $V=\{p,q\}$,
$D=\{d,f\}$ and $E=\{e\}$. Both supplements succeed. Their intersection
is empty and $W=\{p,q\}$. The sets $B_p=\{d\}$ and $B_q=\{f\}$ each
have a witness, but no candidate in $D\setminus E$ repairs both points.
The candidate $e$ repairs both. Adding the strict pair $q<d$ makes $d$
a common D-side witness while leaving $W$ unchanged.

## Proof and dependencies

Only relations and subset are imported. The proof derives the required
parts of the two published results locally.

1. [Base #229 at 834f0d0, Test](https://github.com/aabaa/mizar-evo-base/blob/834f0d00aa0ac4761e6f186dbd48f8c638806398/foundation/src/common_cofinal_supplement.miz#L394)
   applies with the full candidate pool $C\setminus V$ as the bound.
   [Restriction](src/common_cofinal_one_point_repair.miz#L203) turns
   comparability to a member of $C$ into an upper witness for both
   orders. Agreement transfers antichainness to $S$. For either order
   $T$, a reverse edge $cTx$ extends by cofinality to $cTxTz$ with
   $z\in C$, forcing $z=c$. Reflexivity handles equality.
   [Test](src/common_cofinal_one_point_repair.miz#L407) splits witnesses
   into those in $C\cap V$ and those in $H$. Added points witness
   themselves. Thus $H$ succeeds iff it meets $P(x)$ at every original
   gap, meaning every $x\in V$ with $P(x)\cap V=\varnothing$.
2. [Base #265 at 95c4c27, Local](https://github.com/aabaa/mizar-evo-base/blob/95c4c27318e232d9d3856168f5992f9229a8e822/foundation/src/common_cofinal_gap_repair.miz#L589)
   uses this test on both $D$ and $E$. At an original gap each side
   has a peer. All peers on each side lie in its own difference iff
   no peer survives in $I$. [Losses](src/common_cofinal_one_point_repair.miz#L656)
   identifies these points with $W$.
   [Individual](src/common_cofinal_one_point_repair.miz#L669) then
   chooses a witness in $B$ separately for each such point.
3. [Exact](src/common_cofinal_one_point_repair.miz#L709) fixes one $c$
   and applies Test to $I\cup\{c\}$. At **each** $x\in W$ the
   [identification argument of #265](https://github.com/aabaa/mizar-evo-base/blob/95c4c27318e232d9d3856168f5992f9229a8e822/foundation/src/common_cofinal_gap_repair.miz#L807)
   forces any new peer to equal $c$. Conversely, every original gap
   keeps a peer in $I$ or belongs to $W$, where the same $c$ works.
4. [FromD](src/common_cofinal_one_point_repair.miz#L848) restricts
   Exact to $B$. Every member is eligible and outside $I$. In each
   direction it carries the same witness across the equivalence,
   proving the intersection criterion without exchanging quantifiers.

## Comparison record

The sole locked offline comparison used Base
`966bd357269e7e20ad62211fa444f634ef034749` and processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. It returned exit 0,
JSON success and empty stderr. The seven frozen inputs were unchanged.
Both static counts found 190 justifications with at most six atoms.

A supplementary exhaustive check on labelled carriers of sizes zero
through five tested 14,637,879 ordered pairs of successful supplements
and 21,408,586 candidates. Of the 19,520 pairs with multiple lost
points, 19,460 had a common D-side witness and 60 had only individual
D-side witnesses. Independent review and admission remain separate.
