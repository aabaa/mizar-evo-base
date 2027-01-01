# When two restrictions preserve a common maximal chain

[MaximalChainUnionIntersection](src/maximal_chain_union_intersection.miz#L145)
is an original Base candidate for
[N4M01](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8291936260).
Let $R,S$ be partial orders on $A$ with the same comparable pairs of
distinct points. Let $C$ be an inclusion-maximal chain in both orders.
For $X\subseteq A$ write $C_X=C\cap X$. Assume $C_U$ and $C_V$ are
maximal in $U$ and $V$ for $R$. The proof transfers these two assumptions
to $S$, so it suffices to check them in either order.

For each $T\in\{R,S\}$ put
$W_T(x)=\{y\in C\mid x\ne y,\ \neg xTy,\ \neg yTx\}$.
This notation abbreviates a predicate. The supplied set $J$ satisfies
$x\in J\iff x\in U\lor x\in V$ for every object. Write $I=U\cap V$.

* $C_J$ is maximal in $J$ for both orders.
* $C_I$ fails to be maximal in $I$ for $T$ **if and only if** some
  $x\in I\setminus C$ satisfies both inclusions
  $$W_T(x)\cap U\subseteq U\setminus V,\qquad
    W_T(x)\cap V\subseteq V\setminus U.$$
* The same points $x$ work in both orders. At **every** such point
  there are distinct $y,z\in W_R(x)\cap W_S(x)$ with
  $y\in U\setminus V$ and $z\in V\setminus U$. Witnesses outside
  $J$ are unrestricted.

The [point predicates](src/maximal_chain_union_intersection.miz#L93)
express both universal exclusions, the existential failure test and
the pair of actual witnesses. No cofinality or antichain hypothesis is used.

## Dependency on the exact restriction criterion

The source at [Base #200](https://github.com/aabaa/mizar-evo-base/pull/200)
is identified by commit
[9ad8f8accbfe397142fea63b8519e876f3aa0f67](https://github.com/aabaa/mizar-evo-base/blob/9ad8f8accbfe397142fea63b8519e876f3aa0f67/foundation/src/maximal_chain_restriction.miz#L100).
Its Git bytes, published source and saved seventh input agree (SHA-256
`88423e16c94335d312cfe60baa4d929d26165d0288430dba27210737dd3fcccc`).
The only imports are relations and subset. The proof derives the needed
parts locally from the same definitions within the seven inputs.

| Lines in #200 | Use in this proof |
| --- | --- |
| 5–91 | [Definitions](src/maximal_chain_union_intersection.miz#L5) preserve the marked extension test, incomparable pair, blocked outsiders and surviving witnesses. |
| 130–230 | [Rows and Criterion](src/maximal_chain_union_intersection.miz#L169) identify addability with absence of a witness and prove the outsider criterion in both directions. |
| 232–263, giving the test at 103–104 | [Cut](src/maximal_chain_union_intersection.miz#L272) restricts chain rows and proves that maximality of $C_X$ in $X$ is equivalent to survival of a witness in $X$ for each $x\in X\setminus C$. |
| 118–128 and 280–331 | [OnA and Transfer](src/maximal_chain_union_intersection.miz#L305) use agreement on $x,y\in A$ for $y\in C$, even when $y$ is discarded. [Keep](src/maximal_chain_union_intersection.miz#L367) applies Cut on $U,V$ and transfers the two tests. |
| 351–387 | [Loss](src/maximal_chain_union_intersection.miz#L526) specializes the all-lost argument to $I$. A retained obstruction contradicts the positive row, and the two exclusions force that row on every retained member. |

## The two domains

[Lift and Join](src/maximal_chain_union_intersection.miz#L414) take an
outsider in $J$ and use the test on a side containing it. A comparison
with every member of $C_J$ would restrict to that side and contradict
its surviving witness. Cut at $J$ gives both union conclusions.

[Meet](src/maximal_chain_union_intersection.miz#L572) combines Loss with
Cut at $I$. A split point contradicts survival. Conversely, if there
is no split point, an outsider without a surviving witness would itself
supply a split point at line 609. [Points](src/maximal_chain_union_intersection.miz#L642)
transfers the universal conditions, then applies the two side tests at
the same $x$ (lines 674–689). Each selected witness belongs to $C$, so
OnA transfers its incomparability. Membership of $z$ in $V$ and exclusion
of $y$ from $V$ force $y\ne z$ before the joint choice at line 727.

For example, let $a<_R b<_R c$ and $a<_R x$, with $x$ incomparable
to $b,c$, and let $S$ reverse $R$. Take $C=\{a,b,c\}$,
$U=\{a,b,x\}$ and $V=\{a,c,x\}$. The side witnesses are $b,c$.
Their intersection retains only $a$ from the chain, so $x$ can join it.
Adding $b$ to $V$ restores maximality on the intersection even though
$c$ still occurs only in $V$. Empty intersections and nested domains
cannot have a split point under the side hypotheses.

## Local screen and finite checks

The local screen covered 860 distinct statements under 686 names,
including saved and stopped candidates. No matching objective was found.
#200 concerns one restriction. #180 transfers a fixed domain and #185
tests common directions. CommonCofinalRestriction assumes a cofinal
antichain. DirectedOrderChains takes the union of relations. None gives
the two-domain failure criterion with simultaneous exclusive witnesses.

Separate enumeration on labelled carriers of sizes zero through five
used proper chain supersets to decide maximality. Across 44,654 ordered
pairs of orders and 88,036 choices of common maximal chain, all 51,826,151
eligible ordered domain pairs passed. The 1,332,536 intersection failures
included 182,784 with a nonempty restricted chain and 115,760 with
multiple failure points. Equal comparability preserved the full witness
sets and failure points in every case.

## Comparison record

The first and only locked, offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with fixed processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned exit 0, JSON
success and empty stderr. All seven input hashes matched before and
after. The static check counted 156 justifications with at most six
atoms each. The comparison is closed. Independent review of the saved
evidence and formal admission remain pending.
