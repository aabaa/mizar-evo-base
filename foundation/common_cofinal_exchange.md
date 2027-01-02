# Exchanging one member of a common cofinal supplement

[CommonCofinalExchange](src/common_cofinal_exchange.miz#L125) is an original
Base result for [N6M04, item 4](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8294618564).
It extends the [supplement test in Base #229](https://github.com/aabaa/mizar-evo-base/pull/229).

## Statement

Let $R,S$ be partial orders on $A$ agreeing on comparability of distinct
points. Let $C\subseteq U\subseteq A$ be such that $C$ is an $R$-antichain
and is cofinal in $U$ for **both** orders. Fix $V\subseteq U$. A supplement
$H\subseteq C\setminus V$ succeeds when $C\cap(V\cup H)$ is cofinal in
$V\cup H$ for both orders. In a successful supplement a member is
indispensable if deleting it makes the resulting supplement fail.

Write $P(x)=\{c\in C:xRc\lor cRx\}$. An original gap is an $x\in V$
with $P(x)\cap V=\varnothing$. Suppose $D\subseteq C\setminus V$
succeeds, $d\in D$ and $e\in C\setminus(V\cup D)$. Put
$E=(D\setminus\{d\})\cup\{e\}$.

1. $E$ succeeds iff $e\in P(x)$ for every original gap $x$ with
   $P(x)\cap D=\{d\}$.
2. If $E$ succeeds, $e$ is indispensable in $E$ iff $d$ was indispensable
   in $D$.

The test has no requirements on $e$ when $d$ has no such private point.
The target domain after exchange omits $d$ and includes $e$, which covers
itself.

## Use of #229

The [saved source at 834f0d0](https://github.com/aabaa/mizar-evo-base/blob/834f0d00aa0ac4761e6f186dbd48f8c638806398/foundation/src/common_cofinal_supplement.miz#L128)
and its notes match the published files. Only relations and subset are
imported. Lines 5–99 retain the definitions through `SoleDef`. The proof
derives the needed conclusions locally.

- [Restriction](src/common_cofinal_exchange.miz#L186) recovers the common
  witness argument of #229 and #213. Distinct-pair agreement transfers
  antichainness to $S$. For either order $T$, if $y\in C$, $x\in U$ and
  $yTx$, take $z\in C$ with $xTz$. Transitivity and antichainness give
  $y=z$, hence $xTy$. Thus comparability gives an upper witness in both
  orders, with reflexivity handling equality.
- [Test](src/common_cofinal_exchange.miz#L390) proves the gap criterion
  for any $H\subseteq C\setminus V$. This permits the fresh member outside
  $D$. The proof splits witnesses between $C\cap V$ and $H$ and uses
  [Self](src/common_cofinal_exchange.miz#L502) for every added point.
  [Filled](src/common_cofinal_exchange.miz#L542) applies it to $D$.
  [Inserted and Allowed](src/common_cofinal_exchange.miz#L557) show that
  $e\in E$ and $E\subseteq C\setminus V$, so the test applies again.
- [Need](src/common_cofinal_exchange.miz#L597) shows that a witness in
  $E$ for a private point must be $e$. A retained witness would be in
  $D$ and different from $d$. Conversely, [Lost](src/common_cofinal_exchange.miz#L623)
  uses the deletion argument of #229, lines 619–658. If an original gap
  lacks an $E$-witness, each of its $D$-witnesses must equal $d$. Since
  $D$ succeeds there is at least one. Also $e$ cannot be comparable to
  that gap. [Gaps and Works](src/common_cofinal_exchange.miz#L679) combine
  the two directions.
- [EqualMembers](src/common_cofinal_exchange.miz#L688) uses $e\notin D$
  to prove $E\setminus\{e\}=D\setminus\{d\}$. Both deletions therefore
  have identical target domains and restricted antichains. Their failure
  conditions agree. [Swap and Gone](src/common_cofinal_exchange.miz#L717)
  instantiate the union and explicitly exclude $d$ from $V\cup E$.

## Limits of exchange

Take the same order twice on $A=U=\{p,q,d,e,f\}$, with just the strict
pairs $p<d$, $p<e$, $q<d$, $q<f$. Let $V=\{p,q\}$ and $C=\{d,e,f\}$.
Both $\{d\}$ and $\{e,f\}$ are inclusion-minimal successful supplements.
Neither $e$ nor $f$ alone can replace $d$, since each misses one of its
two private points. No general exchange axiom is used.

## Comparison record

The sole locked offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` used processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. It returned exit 0, JSON
success and empty stderr. All seven input hashes stayed unchanged.
Both static counts give 158 justifications and at most six atoms per
justification.

A supplementary exhaustive check on labelled carriers of sizes zero
through five tested 1,097,384 eligible exchanges. Of 953,994 successes,
133,406 had both exchanged members indispensable and 820,588 had both
dispensable. The other 143,390 exchanges failed. The comparison is
closed. Independent saved review and formal admission remain separate.
