# When an exchange makes a retained witness indispensable

[CommonCofinalRetained](src/common_cofinal_retained.miz#L152) is an original
Base result for [N7M03, item 3](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8295957840).

## Statement

Let $R,S$ be partial orders on $A$ agreeing on comparability of distinct
points. Suppose $C\subseteq U\subseteq A$, $C$ is an $R$-antichain, and
$C$ is cofinal in $U$ for each order. Fix $V\subseteq U$. A supplement
$H\subseteq C\setminus V$ succeeds if $C\cap(V\cup H)$ is cofinal in
$V\cup H$ for both orders. A member of a successful supplement is
indispensable if its deletion makes the resulting supplement fail.
Deletion reduces the domain and the restricted antichain together.

Take $D\subseteq C\setminus V$, $d\in D$ and $e\in C\setminus(V\cup D)$.
Write $B=D\setminus\{d\}$ and $E=B\cup\{e\}$. Assume **both $D$ and $E$
succeed**. Fix $f\in B$. The proof never requires $B$ to succeed.

Write $P(x)=\{c\in C\mid xRc\lor cRx\}$. An original gap is an $x\in V$
with $P(x)\cap V=\varnothing$. Use the same targets for both tests,
namely the original gaps with $P(x)\cap B=\{f\}$.

| Supplement | $f$ is indispensable iff |
| --- | --- |
| Before, $D$ | Some target $x$ has $d\notin P(x)$. |
| After, $E$ | Some target $x$ has $e\notin P(x)$. |

If $f$ was dispensable, it becomes indispensable **iff** some original gap
$x$ has $P(x)\cap D=\{d,f\}$ and $e\notin P(x)$. This is exactly
[misses_pair](src/common_cofinal_retained.miz#L146). The sole witness in
$B$ is $f$, and $d$ is also a witness. If $f$ instead loses indispensability,
$e$ covers **every** original gap with $P(x)\cap D=\{f\}$.

## Derivation from the saved sources

The two published sources and their notes match the supplied comparison
archives. Only relations and subset are imported. The proof derives the
needed parts locally.

1. [Base #238 at 619bfdd](https://github.com/aabaa/mizar-evo-base/blob/619bfdd373605bf8d999065d91340cb174d125f0/foundation/src/common_cofinal_exchange.miz#L186)
   supplies the restriction and gap arguments for arbitrary eligible
   supplements. [ThinS](src/common_cofinal_retained.miz#L191) transfers
   antichainness. [Transfer](src/common_cofinal_retained.miz#L232) uses
   reflexivity on equal points and agreement otherwise. For either order
   $T$, if $y\in C$, $x\in U$ and $yTx$, choose $z\in C$ with $xTz$.
   Then $yTz$ forces $y=z$, giving $xTy$. Hence a comparable member of
   $C$ witnesses both cofinalities. [Test](src/common_cofinal_retained.miz#L418)
   splits the witnesses into $C\cap V$ and the supplement. Each added
   point [covers itself](src/common_cofinal_retained.miz#L530).
2. [Base #229 at 834f0d0](https://github.com/aabaa/mizar-evo-base/blob/834f0d00aa0ac4761e6f186dbd48f8c638806398/foundation/src/common_cofinal_supplement.miz#L538)
   gives the deletion argument. [Deletion](src/common_cofinal_retained.miz#L554)
   applies it to any successful eligible $H$. A gap witnessed only by
   $f$ forces $f$ into every successful subfamily. Conversely, if deletion
   leaves a gap without a witness, success of $H$ supplies a witness and
   all such witnesses must equal $f$. [Survives](src/common_cofinal_retained.miz#L626)
   applies Test to the reduced supplement.
3. [The replacement step of #238](https://github.com/aabaa/mizar-evo-base/blob/619bfdd373605bf8d999065d91340cb174d125f0/foundation/src/common_cofinal_exchange.miz#L555)
   yields [Allowed](src/common_cofinal_retained.miz#L719) and
   [Kept](src/common_cofinal_retained.miz#L748). Thus the two applications
   of Deletion at [OldTest and NewTest](src/common_cofinal_retained.miz#L754)
   have the required membership, eligibility and success. In particular
   $e$ lies outside $D$, so $e\ne f$.
4. [SplitSole](src/common_cofinal_retained.miz#L781) uses the replacement
   membership rule twice, restoring $d$ or inserting $e$. In $B\cup\{p\}$
   for $p\in\{d,e\}$, $f$ is the sole witness exactly when it is sole
   in $B$ and $p$ misses the point. [PrivateTest](src/common_cofinal_retained.miz#L869)
   carries the same gap through both directions. [Before and After](src/common_cofinal_retained.miz#L941)
   combine this with the two deletion tests.
5. [Gain](src/common_cofinal_retained.miz#L957) takes the target missed
   by $e$. If $d$ also missed it, $f$ would already have been indispensable.
   Conversely the same gap with witnesses $d,f$ and missed by $e$ certifies
   the gain. [Loss](src/common_cofinal_retained.miz#L1033) applies SplitSole
   to each old private gap. It is a target, so if $e$ missed it, $f$ would
   still be indispensable.

## Why coverage of the old private gaps alone is insufficient

Use the same order twice on $A=U=\{x,y,d,e,f\}$ with just the strict
pairs $x<f$, $x<e$, $y<f$, $y<d$. Take $C=\{d,e,f\}$, $V=\{x,y\}$,
$D=\{d,f\}$ and $E=\{e,f\}$. Both supplements succeed. The only old
private gap for $f$ is $x$, and $e$ covers it. But $y$ loses $d$ and
becomes private for $f$, so $f$ remains indispensable.

## Comparison record

The sole locked offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` used processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. It returned exit 0,
JSON success and empty stderr. The seven input hashes were unchanged.
Both static checks counted 223 justifications with at most six atoms
each, treating unopened quantified formulas as atoms.

A supplementary enumeration on labelled carriers of sizes zero through
five checked 177,582 eligible choices with a retained member. There were
7,164 gains, 7,164 losses, 8,484 cases of indispensability both times,
and 154,770 cases of dispensability both times. The comparison is closed.
Independent saved review and formal admission remain separate.
