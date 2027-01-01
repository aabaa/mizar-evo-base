# Restricting a common cofinal antichain

[CommonCofinalRestriction](src/common_cofinal_restriction.miz#L105) is an
original Base result for [N2M12](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8289282210).
Let $R,S$ be partial orders on $A$ with the same comparable pairs of
distinct points. Supply $C\subseteq U\subseteq A$ and $V\subseteq U$.
Assume $C$ is an $R$-antichain and is cofinal in $U$ for both orders.
Agreement makes it an $S$-antichain as well.

Set $B=C\cap V$. Then $B$ is cofinal in $V$ for both orders iff

$$
\forall x\in V\quad \exists c\in B\quad (xRc\lor cRx).
$$

The test includes $c=x$. Either order gives the same test. When it
holds, every object $x$ satisfies

$$
\operatorname{Max}_R(V,x)\iff x\in C\cap V\iff\operatorname{Max}_S(V,x).
$$

Here maximality requires membership in $V$ and excludes a distinct
upper point in $V$. If cofinality fails in either order, there is
an $x\in V$ with a common upper point in $C$ such that

$$
\forall c\in C\quad (xRc\lor cRx\lor xSc\lor cSx)\implies c\notin V.
$$

## Where the prior results enter

The supplied published sources and notes matched the saved comparisons
at both heads. The proof imports only `.relations` and `.subset` and
derives the needed implications locally.

1. [#186, CommonCofinality at 41d39f3](https://github.com/aabaa/mizar-evo-base/blob/41d39f3e47b738ce383af49bdffa3280002ce250/foundation/src/common_cofinality.miz#L87)
   supplies the weak orders, distinct-pair agreement, and upper and
   maximal point tests. [ThinS](src/common_cofinal_restriction.miz#L140)
   transfers the antichain condition on $C$.
2. [#171, CofinalAntichain at 0fd6653](https://github.com/aabaa/mizar-evo-base/blob/0fd6653a0a310caed37c0e86c713b90012c6b3d5/foundation/src/cofinal_antichain.miz#L55)
   gives the cofinality-guarded maximality criterion. On the strict
   part of a weak order $T$, membership or a strictly higher witness
   is equivalent to weak upper coverage by reflexivity.
   [Criterion](src/common_cofinal_restriction.miz#L164) proves the needed
   direction. If $x$ belongs to the cofinal antichain and $xTy$, extend
   to $yTz$ with $z$ in the antichain. Transitivity forces $xTz$,
   antichainness gives $x=z$, and antisymmetry gives $x=y$.
   Conversely, a maximal point equals its cofinal witness.
3. [OriginalR and OriginalS](src/common_cofinal_restriction.miz#L256)
   use both supplied cofinalities on $U$. Thus a comparable $c\in C$
   cannot lie strictly below $x\in V$ in either order.
   [Transfer](src/common_cofinal_restriction.miz#L293) uses reflexivity
   on the diagonal and agreement elsewhere. Every such $c$ satisfies
   $xRc$ and $xSc$.
4. [Witnesses](src/common_cofinal_restriction.miz#L347) applies the common
   witness argument of #186 CF1 to the very same retained point.
   [Coverage](src/common_cofinal_restriction.miz#L485) quantifies the
   pointwise equivalence over $V$ as in CF2. [Restrict and Maxima](src/common_cofinal_restriction.miz#L496)
   inherit antichainness and apply the guarded criterion again, this
   time to $B$ in $V$ for each order.
5. [Missing](src/common_cofinal_restriction.miz#L437) takes the uncovered
   point itself as the [loss witness](src/common_cofinal_restriction.miz#L94).
   Applying the common witness argument to all of $C$ ensures that
   its original witnesses existed. Any one still in $V$ would pass
   the test. [NoLoss](src/common_cofinal_restriction.miz#L545) proves
   that absence of such a point implies coverage.

## Why changing the domain matters

Take $U=\{a,b,c,d\}$ and $C=\{c,d\}$. Put $a<_R b$ and $b<_S a$,
with both $a,b$ below both incomparable points $c,d$ in each order.
For $V=\{a,b,c\}$, the surviving singleton $\{c\}$ is cofinal and
gives all maximal points of $V$ in both orders. The fixed-domain CFD
query for the same singleton in $U$ fails at $d$.
For $V=\{a,b\}$ both original witnesses disappear. Either remaining
point witnesses failure, and the two orders now have different maxima.

The empty restriction passes vacuously. If $B$ is empty and $V$ is
inhabited, every retained point witnesses failure. No upward closure,
finiteness or general existence principle is assumed. Equality with
the maximal points alone is never used to infer cofinality.

## Comparison record

The first and only locked, offline comparison used Base
`966bd357269e7e20ad62211fa444f634ef034749` and processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. It returned exit 0,
JSON success and empty stderr. All seven inputs retained their hashes.
The static check counted 122 justifications with at most six atoms each,
counting unopened quantified formulas as atoms.

A separate enumeration on labelled carriers of sizes zero through five
checked 44,654 ordered pairs of orders with matching comparability,
803,419 choices including $U,C$, and 4,551,996 restrictions.
The 3,367,820 successes gave both maximality equalities. All 1,184,176
failures had a loss witness. The comparison is closed. Independent
audit and formal admission remain pending.
