# Dominance of one-point repairs

[CommonCofinalRepairDominance](src/common_cofinal_repair_dominance.miz#L132)
is an original Base result for
[N12M10](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8303240479).
It compares two insertions into the same intersection of supplements.

Let $R,S$ be partial orders on $A$ agreeing on comparability of distinct
points. Assume $C\subseteq U\subseteq A$, that $C$ is an $R$-antichain,
and that $C$ is cofinal in $U$ for both orders. Fix $V\subseteq U$.
A supplement $H$ [succeeds](src/common_cofinal_repair_dominance.miz#L80)
on $X$ if $C\cap(X\cup H)$ is cofinal in $X\cup H$ for both orders.

Take $D,E\subseteq C\setminus V$ successful on $V$ and put $I=D\cap E$.
Write $P(x)=\{c\in C:xRc\lor cRx\}$. Supply the
[exact lost set](src/common_cofinal_repair_dominance.miz#L96)

$$
W=\{x\in V:P(x)\cap V=\varnothing\ \land\ P(x)\cap I=\varnothing\}.
$$

For $y\in C\setminus V$ put $N_W(y)=\{x\in W:y\in P(x)\}$.
For a requirement $T\subseteq W$, keep $X_T=V\setminus(W\setminus T)$.
Say that $y$ [repairs](src/common_cofinal_repair_dominance.miz#L113)
$T$ if $I\cup\{y\}$ succeeds on $X_T$. This retains every point outside
the lost set and waives exactly the unrequested losses. At $T=W$ the
domain before insertion is the original $V$.

For **any** $a,b\in C\setminus V$ the result is

$$
N_W(a)\subseteq N_W(b)
\quad\Longleftrightarrow\quad
\forall T\subseteq W,\quad
(a\text{ repairs }T\ \Longrightarrow\ b\text{ repairs }T).
$$

## Proof and use of the parents

Only relations and subset are imported. The proof rederives the needed
parts of the published arguments under their order hypotheses.

1. [#229 at 834f0d0, Test](https://github.com/aabaa/mizar-evo-base/blob/834f0d00aa0ac4761e6f186dbd48f8c638806398/foundation/src/common_cofinal_supplement.miz#L394)
   applies to $X\subseteq V$ with bound $C\setminus V\subseteq C\setminus X$.
   [Restriction](src/common_cofinal_repair_dominance.miz#L189) turns a
   comparable point of $C$ into an upper witness in both orders.
   Distinct-point agreement transfers the antichain to $S$. In either
   order a reverse edge $c\le x$ extends to $c\le x\le z$ for some
   $z\in C$, forcing $c=z$. Reflexivity handles equality.
   [Test](src/common_cofinal_repair_dominance.miz#L415) splits witnesses
   between $C\cap X$ and $H$. Each added point witnesses itself, so only
   original gaps in $X$ need a peer in $H$.
2. [#281 at 2162327, Exact](https://github.com/aabaa/mizar-evo-base/blob/2162327a55325d220c7208c691156db52ee0a6ab/foundation/src/common_cofinal_one_point_repair.miz#L709)
   fixes one $y$ for all losses. [Works](src/common_cofinal_repair_dominance.miz#L574)
   applies Test to $H=I\cup\{y\}$. At a lost point
   [Identify](src/common_cofinal_repair_dominance.miz#L621) excludes
   every peer in $I$, leaving only $y$. Conversely every original gap
   retains a peer in $I$ or needs this same $y$. This
   [reduction](src/common_cofinal_repair_dominance.miz#L686) needs only
   the bound on $I$ and the exact loss predicate once the orders and
   restriction are fixed. Both parent successes remain in the statement.
3. [Safe](src/common_cofinal_repair_dominance.miz#L699) shows that each
   member of $C\cap V$ witnesses itself, hence lies outside $W$.
   Thus $C\cap X_T=C\cap V$. [Remaining](src/common_cofinal_repair_dominance.miz#L751)
   proves that the new lost set is precisely $T$. Applying the
   [reduction at this restriction](src/common_cofinal_repair_dominance.miz#L780)
   gives $y$ repairs $T$ iff $T\subseteq N_W(y)$.
4. [Forward](src/common_cofinal_repair_dominance.miz#L810) carries each
   hit in $T$ from $a$ to $b$. For the
   [converse](src/common_cofinal_repair_dominance.miz#L847), take
   $x\in N_W(a)$ and request only $\{x\}$. Candidate $a$ repairs it,
   so dominance gives a repair by $b$ and therefore $x\in N_W(b)$.

Every candidate repairs the empty requirement. If $W=\varnothing$ all
neighborhoods are empty and dominance holds in both directions. Candidates
in $I$ have empty neighborhoods even when $W$ is nonempty.

## Why testing all of W once is insufficient

Take the same order twice on $A=U=\{p,q,a,b,e\}$ with exactly the strict
pairs $p<a$, $q<b$, $p<e$, $q<e$. Let $C=\{a,b,e\}$, $V=\{p,q\}$,
$D=\{a,b\}$ and $E=\{e\}$. Both supplements succeed, $I=\varnothing$ and
$W=V$. Neither $a$ nor $b$ repairs $W$, so the implication for $W$ alone
is vacuous. The requirement $\{p\}$ succeeds with $a$ and fails with $b$.

## Comparison record

The sole locked offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned exit 0, JSON success
and empty stderr. All seven inputs were unchanged. Both static counts
found 188 justifications with at most six atoms each.

A supplementary enumeration on labelled carriers of sizes zero through
five grouped successful supplement pairs by intersection. It checked
299,470 ordered candidate pairs with nonempty $W$ across 685,760
subrequirements. In 120 cases a singleton exposed a failure invisible
at $W$ alone. The comparison is closed pending independent review.
