# When a successful exchange preserves inclusion minimality

[CommonCofinalMinimalExchange](src/common_cofinal_minimal_exchange.miz#L168)
is an original Base result for [N8M06, item 6](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8297347272).

## Statement

Let $R,S$ be partial orders on $A$ with the same comparability on distinct
points. Let $C\subseteq U\subseteq A$ be an $R$-antichain cofinal in $U$
for both orders. Fix $V\subseteq U$. A supplement $H\subseteq C\setminus V$
[succeeds](src/common_cofinal_minimal_exchange.miz#L79) when
$C\cap(V\cup H)$ is cofinal in $V\cup H$ for both orders. It is
[inclusion-minimal](src/common_cofinal_minimal_exchange.miz#L155) when it
succeeds and no proper subset succeeds. A member is indispensable if
deleting it causes failure, with both the domain and the restricted
antichain recomputed.

Take an inclusion-minimal supplement $D$, a member $d\in D$ and a fresh
$e\in C\setminus(V\cup D)$. Put $B=D\setminus\{d\}$ and suppose
$E=B\cup\{e\}$ succeeds. No general exchange principle is assumed.

Write $P(x)=\{c\in C\mid xRc\lor cRx\}$. An **original gap** is a point
$x\in V$ with $P(x)\cap V=\varnothing$. Then $e$ is indispensable and

$$
E\text{ is inclusion-minimal}\quad\Longleftrightarrow\quad
\forall f\in B\ \exists\text{ an original gap }x\quad
P(x)\cap B=\{f\}\ \land\ e\notin P(x).
$$

The test for each $f$ is exactly its indispensability in $E$. If $e$
covers every original gap with $P(x)\cap D=\{f\}$, then for $f$ to remain
indispensable there must be a different original gap $x$ with
$P(x)\cap D=\{d,f\}$ and $e\notin P(x)$. Membership in $B$ alone says
nothing about continued indispensability.

## Proof and use of the saved sources

Only relations and subset are imported. The proof keeps the definitions
through [PairDef](src/common_cofinal_minimal_exchange.miz#L146) from
[Base #246 at 6b5667e](https://github.com/aabaa/mizar-evo-base/blob/6b5667ea0f3bac739ed592c0f7fc6c9ee3fbdad7/foundation/src/common_cofinal_retained.miz#L5)
and uses [the inclusion definition from #229](https://github.com/aabaa/mizar-evo-base/blob/834f0d00aa0ac4761e6f186dbd48f8c638806398/foundation/src/common_cofinal_supplement.miz#L123).
The needed arguments are derived locally.

1. [Test](src/common_cofinal_minimal_exchange.miz#L433) recovers the gap
   criterion of [#246, lines 191–551](https://github.com/aabaa/mizar-evo-base/blob/6b5667ea0f3bac739ed592c0f7fc6c9ee3fbdad7/foundation/src/common_cofinal_retained.miz#L191).
   Distinct-point agreement transfers the antichain to $S$, and reflexivity
   handles equality. For either order $T$, if $y\in C$, $x\in U$ and $yTx$,
   choose $z\in C$ with $xTz$. Transitivity and antichainness force $y=z$.
   Thus a comparable member of $C$ is an upper witness in both orders.
   Each added point covers itself. Success is equivalent to covering
   every gap left by $C\cap V$.
2. [Necessary](src/common_cofinal_minimal_exchange.miz#L569) applies inclusion
   minimality to a single deletion. In particular $D$ succeeds and $B$ fails.
   [Allowed](src/common_cofinal_minimal_exchange.miz#L766) gives eligibility
   of $E$. The proof of [#238 Essential, lines 685–712](https://github.com/aabaa/mizar-evo-base/blob/619bfdd373605bf8d999065d91340cb174d125f0/foundation/src/common_cofinal_exchange.miz#L685)
   is used at [Essential](src/common_cofinal_minimal_exchange.miz#L798).
   Freshness gives $E\setminus\{e\}=B$, so the two deletion tests have
   identical domains and restricted antichains. [InsertedNeeded](src/common_cofinal_minimal_exchange.miz#L826)
   transfers indispensability from $d$ to $e$.
3. For any eligible successful supplement, [Deletion](src/common_cofinal_minimal_exchange.miz#L647)
   identifies indispensable members by their private gaps. Without such a
   gap, every gap retains a witness. [NewTest](src/common_cofinal_minimal_exchange.miz#L851)
   applies this to $E$ and $f\in B$. Since $f\ne e$, the
   [#246 split and after-test](https://github.com/aabaa/mizar-evo-base/blob/6b5667ea0f3bac739ed592c0f7fc6c9ee3fbdad7/foundation/src/common_cofinal_retained.miz#L781)
   at [SplitSole](src/common_cofinal_minimal_exchange.miz#L871) and
   [After](src/common_cofinal_minimal_exchange.miz#L1031) give exactly
   $P(x)\cap B=\{f\}$ and $e\notin P(x)$ for an $E$-private gap.
4. [PairNeeded](src/common_cofinal_minimal_exchange.miz#L1040) keeps that
   same $x$. If $d$ missed it too, restoring $d$ would make $x$ an old
   $f$-private gap, contradicting coverage by $e$. Hence $d$ covered $x$,
   and $f$ was its sole other witness in $D$. This argument applies to
   previously indispensable $f$, where the gain hypothesis of #246 fails.
5. [Forward](src/common_cofinal_minimal_exchange.miz#L1096) applies necessity
   to each retained member. [Backward](src/common_cofinal_minimal_exchange.miz#L1122)
   combines their tests with the result for $e$. Every member of $E$ now
   has a private gap, so [Forced](src/common_cofinal_minimal_exchange.miz#L596)
   puts every member into every successful subfamily. This proves inclusion
   minimality even for infinite supplements. When $B$ is empty the retained
   test is vacuous and the result for $e$ suffices.

## Why the second witness matters

Use the same order twice on $A=U=\{x,y,z,d,e,f\}$, with $V=\{x,y,z\}$,
$C=\{d,e,f\}$ and $D=\{d,f\}$. Take exactly the strict pairs
$x<f$, $x<e$, $y<d$, $y<e$, $z<d$, $z<f$. The gaps $x,y$ force $f,d$
respectively in $D$. After exchange, $e$ covers both, but $z$ forces $f$
and $y$ forces $e$. Adding the single pair $z<e$ preserves success and
makes $f$ dispensable.

## Comparison record

The sole locked offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned exit 0, JSON success
and empty stderr. All seven input hashes were unchanged. Both static
counts gave 254 justifications with at most six atoms each.

Supplementary enumeration checked 126,302 successful swaps on labelled
carriers through size five and 131,904 in a height-two family with four
lower points and four maxima. Of these, 230,678 preserved minimality and
27,528 lost it. The comparison is closed pending independent saved review.
No formal admission or pin was made.
