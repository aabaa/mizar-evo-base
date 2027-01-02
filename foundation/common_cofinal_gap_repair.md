# Repairing the intersection of two common cofinal supplements

[CommonCofinalGapRepair](src/common_cofinal_gap_repair.miz#L132) is an
original Base result for [N8M14, item 14](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8297375190).

Let $R,S$ be partial orders on $A$ agreeing on comparability of distinct
points. Assume $C\subseteq U\subseteq A$, that $C$ is an $R$-antichain,
and that $C$ is cofinal in $U$ for both orders. Fix $V\subseteq U$.
A supplement $H\subseteq C\setminus V$ **succeeds** if
$C\cap(V\cup H)$ is cofinal in $V\cup H$ for both orders.

Write $P(x)=\{c\in C:xRc\lor cRx\}$. An **original gap** is an $x\in V$
with $P(x)\cap V=\varnothing$. Let $D,E$ be successful supplements of the
same $V$, and write $I=D\cap E$.

1. $D\cup E$ succeeds.
2. $I$ fails iff there is an original gap $x$ for which
   $\varnothing\ne P(x)\cap D\subseteq D\setminus E$ and
   $\varnothing\ne P(x)\cap E\subseteq E\setminus D$.
   Call each such $x$ a **lost gap**.
3. If exactly one gap $x$ is lost, then for every $y\in C\setminus V$,
   $I\cup\{y\}$ succeeds iff $y\notin I$ and $y\in P(x)$.
   There is a repair in $D\setminus E$ and another in $E\setminus D$.
   The two are distinct because the differences are disjoint.

## Proof and use of the saved results

The comparison imports only relations and subset. Lines 2–90 preserve
the shared imports and definitions of
[Base #229 at 834f0d0](https://github.com/aabaa/mizar-evo-base/blob/834f0d00aa0ac4761e6f186dbd48f8c638806398/foundation/src/common_cofinal_supplement.miz#L2)
and [Base #238 at 619bfdd](https://github.com/aabaa/mizar-evo-base/blob/619bfdd373605bf8d999065d91340cb174d125f0/foundation/src/common_cofinal_exchange.miz#L2).
The proof derives the needed steps locally.

- [Restriction](src/common_cofinal_gap_repair.miz#L193) uses the two
  original cofinalities. Distinct-pair agreement transfers antichainness
  to $S$, and reflexivity covers equality. For either order $T$, if
  $cTx$ with $c\in C$ and $x\in U$, choose $z\in C$ with $xTz$.
  Transitivity gives $cTz$, so $c=z$. Thus a peer in $C$ gives an upper
  witness for both orders.
- [Test](src/common_cofinal_gap_repair.miz#L397) uses #229 lines 394–527
  in the form proved in #238 lines 390–523 for **every**
  $H\subseteq C\setminus V$. [Split](src/common_cofinal_gap_repair.miz#L421)
  separates the old witnesses from those in $H$. Each added point
  [covers itself](src/common_cofinal_gap_repair.miz#L509). Hence success
  is equivalent to meeting $P(x)$ for every original gap. This yields
  [FilledD and FilledE](src/common_cofinal_gap_repair.miz#L536).
  [UnionWorks](src/common_cofinal_gap_repair.miz#L550) keeps the
  $D$-witnesses and applies the test on the enlarged domain.
- [Local](src/common_cofinal_gap_repair.miz#L589) adapts #229 lines
  619–658. If a gap has no peer in $I$, any $D$-peer belonging to $E$
  would survive, and conversely for $E$. Both sides have peers by the
  preceding test. Conversely a common peer contradicts confinement to
  the differences. [Failure](src/common_cofinal_gap_repair.miz#L678)
  applies the test at $I$, whose domain omits the discarded points.
- [Exact](src/common_cofinal_gap_repair.miz#L750) uses #238 lines
  557–622 to check eligibility and identify the inserted witness.
  The common part has no peer for $x$, so any witness after insertion
  must be $y$ and must be outside $I$. Conversely,
  [Enough](src/common_cofinal_gap_repair.miz#L827) keeps each surviving
  peer. Uniqueness forces any original gap without one to equal $x$,
  where $y$ works. [Side](src/common_cofinal_gap_repair.miz#L875)
  applies this equivalence to a peer from each successful supplement.

## Example

Use the same order twice with $A=U=\{p,q,d,e,f,h\}$ and just the
strict pairs $p<d$, $p<e$, $p<f$, $q<h$. Take $C=\{d,e,f,h\}$,
$V=\{p,q\}$, $D=\{d,h\}$ and $E=\{e,h\}$. Both $p$ and $q$ are
original gaps. Only $p$ is lost, since $h$ still covers $q$. Either
$d$ or $e$ repairs $I=\{h\}$, as does $f$ outside the union.

## Comparison record

The single locked offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` used processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. It returned exit 0, JSON
success and empty stderr. All seven frozen inputs were unchanged.
Both static counts found 204 justifications with at most six atoms.

A supplementary exhaustive check on labelled carriers of sizes zero
through five tested 14,637,879 ordered pairs of successful supplements.
Of 156,048 intersection failures, 136,528 lost exactly one gap. The
check tested 317,020 candidates in those cases. The comparison is
closed. Independent review and formal admission remain separate.
