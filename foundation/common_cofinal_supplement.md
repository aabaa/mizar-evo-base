# Minimal supplements of a common cofinal antichain

[CommonCofinalSupplement](src/common_cofinal_supplement.miz#L128) is an
original Base result for [N5M06, item 6](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8293240391).
It extends the restriction test in [Base #213](https://github.com/aabaa/mizar-evo-base/pull/213).

Let $R,S$ be partial orders on $A$ agreeing on comparability of distinct
points. Assume $C\subseteq U\subseteq A$, that $C$ is an $R$-antichain,
and that $C$ is cofinal in $U$ for **each** order. Take any
$V\subseteq U$ and a supplied $D\subseteq C\setminus V$.

Write $P(x)=\{c\in C:xRc\lor cRx\}$, including equality. An **original
gap** is an $x\in V$ with $P(x)\cap V=\varnothing$. For $E\subseteq D$
write $W_E=V\cup E$. Say $E$ **succeeds** if $C\cap W_E$ is cofinal
in $W_E$ for both orders. The proof uses these as point tests.

1. $D$ succeeds iff $P(x)\cap D\ne\varnothing$ for every original gap.
2. Suppose $D$ succeeds and $d\in D$. Then $D\setminus\{d\}$ fails iff
   some original gap satisfies $P(x)\cap D=\{d\}$. Call such an $x$ a
   **private point** for $d$.
3. For successful $D$, every one-point deletion fails iff every $d\in D$
   has a private point, iff $D$ is inclusion-minimal among successful
   supplements. This allows incomparable minimal supplements.

## Derivation from the saved restriction test

The published source and notes at [#213 head b9b75e3](https://github.com/aabaa/mizar-evo-base/blob/b9b75e31e778e718a65b8b726f19e579290ef2f4/foundation/src/common_cofinal_restriction.miz#L105)
match the saved comparison. With only the two Base imports available,
the proof uses the same order, comparability, antichain, upper witness,
cofinality, peer and coverage definitions and derives the needed
implications locally.

- [ThinS](src/common_cofinal_supplement.miz#L165) transfers antichainness
  on $C$ using distinct-pair agreement on $A$. [Transfer](src/common_cofinal_supplement.miz#L206)
  uses reflexivity on the diagonal. [Orient](src/common_cofinal_supplement.miz#L237)
  uses the guarded maximality argument of #213 for each order $T$.
  If $y\in C$ and $yTx$ for $x\in U$, cofinality gives $xTz$ with
  $z\in C$. Then $yTz$, so $y=z$ and $xTy$. Thus every peer in $C$
  is an upper witness in both orders, including peers outside $V$.
- [Witnesses](src/common_cofinal_supplement.miz#L299) uses that same peer
  for both orders. Conversely an $R$-upper witness is a peer.
  [Restriction](src/common_cofinal_supplement.miz#L188) quantifies this
  over any $W\subseteq U$, recovering #213's coverage equivalence.
- [Test](src/common_cofinal_supplement.miz#L394) applies it at $W_E$ for
  every $E\subseteq D$. [Split](src/common_cofinal_supplement.miz#L418)
  separates the witnesses in $C\cap V$ from those in $E$. Each added
  point [witnesses itself](src/common_cofinal_supplement.miz#L506).
  Only the original gaps still require a witness in $E$.
- [Forced](src/common_cofinal_supplement.miz#L538) shows that a private
  point for $d$ forces $d$ into every successful $E\subseteq D$.
  [Pointwise](src/common_cofinal_supplement.miz#L581) applies this to
  $E=D\setminus\{d\}$ and proves $d\notin W_E$. Conversely, if an
  original gap loses all witnesses in this deletion, every peer it had
  in $D$ must equal $d$. Success of $D$ guarantees one existed.
- [Global](src/common_cofinal_supplement.miz#L680) uses both directions.
  A minimal successful supplement cannot lose a member and still
  succeed. If every member has a private point, every successful
  $E\subseteq D$ contains all of $D$. This works for infinite $D$ too.

## Why the target domain changes

Take the same order twice, with $a$ below incomparable $b,c$ and no
other strict pairs. Let $U=\{a,b,c\}$, $C=D=\{b,c\}$ and $V=\{a\}$.
Removing $b$ leaves $\{c\}$ cofinal in $\{a,c\}$. Keeping $b$ as
a target would falsely report failure. Either singleton is minimal.
If $V$ has no gaps, including $V=\varnothing$, the empty supplement
is the unique minimal one. No general existence or least-size claim
is required.

## Comparison record

The sole locked, offline comparison used Base
`966bd357269e7e20ad62211fa444f634ef034749` and processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. It returned exit 0,
JSON success and empty stderr. The seven input hashes were unchanged.
The static check counted 156 justifications with at most six distinct
atoms each, treating unopened quantified formulas as atoms.

An exhaustive check on labelled carriers of sizes zero through five
tested 8,319,509 supplements over 4,551,996 restrictions. Of 6,992,353
successes, 4,613,858 were inclusion-minimal. Of 4,216,677 deletions,
1,388,938 failed and the other 2,827,739 succeeded on the reduced domain.
The comparison is closed. Independent review and formal admission
remain separate.
