# Where reversals can occur after one deletion

[ReversalLocalization](src/reversal_localization.miz#L113) is an original
Base candidate for [N3M01](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8290531160).
Let $R,S$ be partial orders on $A$ with the same comparable pairs of
distinct points. Let $C\subseteq A$ be an $R$-chain and $p\in C$. Suppose
each distinct pair in $C\setminus\{p\}$ has a direction shared by both
orders. Write $x<_R y$ for $xRy$ with $x\ne y$, and similarly for $S$.

A [partner](src/reversal_localization.miz#L92) of $p$ is a distinct
$q\in C$ whose order relative to $p$ reverses in $S$. All partners lie
on **at most one side** of $p$ in $R$. The left partners form a final
segment of the points below $p$ in $C$, and the right partners form an
initial segment of the points above $p$. Both segments may be empty.

## Using the archived proof

The reference is [Base #198](https://github.com/aabaa/mizar-evo-base/pull/198)
at `c77cc51db6573cd149bacb7e138ab438596e7c22`. Its archive has SHA-256
`53ad36397db247437f594061041d3815bc0f99a7f66ec0b974cf87619d7379af`.
The isolated comparison includes only the two Base imports and derives
the needed facts locally.

| Archived ChainOneDeletion | Use in ReversalLocalization |
| --- | --- |
| [Order, chain and reversal definitions, lines 2–82](https://github.com/aabaa/mizar-evo-base/blob/c77cc51db6573cd149bacb7e138ab438596e7c22/foundation/src/chain_one_deletion.miz#L2) and AfterDef, lines 89–95 | [Definitions](src/reversal_localization.miz#L2) retain the distinctness guard and the test for deletion. |
| [Survivors and Kept, lines 194–196 and 204–205](https://github.com/aabaa/mizar-evo-base/blob/c77cc51db6573cd149bacb7e138ab438596e7c22/foundation/src/chain_one_deletion.miz#L194) | [Lines 145–158](src/reversal_localization.miz#L145) obtain a shared direction for any two distinct survivors. |
| [AntiR, AntiS and Same, lines 179–184](https://github.com/aabaa/mizar-evo-base/blob/c77cc51db6573cd149bacb7e138ab438596e7c22/foundation/src/chain_one_deletion.miz#L179) | [Lines 159–165](src/reversal_localization.miz#L159) use both antisymmetry laws to turn the shared direction into agreement in both orientations. |

## Why the partners form a segment

**One side.** Suppose $x<_R p<_R y$ and both partners reverse. Then
$y<_S p<_S x$. Transitivity gives $xRy$ and $ySx$. Since $x,y$ survive,
[agreement](src/reversal_localization.miz#L229) gives $xSy$ if they
are distinct. Antisymmetry in $S$ forces equality, which would contradict
antisymmetry in $R$ and $x\ne p$. Thus any left partner rules out every
right partner. [Vacant](src/reversal_localization.miz#L259) handles
the case of no left witness, including a singleton chain.

**All intermediate points.** Fix a partner $q$ and a strict intermediate
$t\in C$. [Kept, Rule and Same](src/reversal_localization.miz#L298)
apply deletion agreement to $q,t$ since both differ from $p$ and from
each other. The two uses of this fact are explicit.

| In $R$ | Reversal at $q$ | Agreement on $q,t$ | Transitivity in $S$ |
| --- | --- | --- | --- |
| $q<_R t<_R p$ | $pSq$ | [$qSt$](src/reversal_localization.miz#L317) | $pSt$, so $t$ is a left partner |
| $p<_R t<_R q$ | $qSp$ | [$tSq$](src/reversal_localization.miz#L336) | $tSp$, so $t$ is a right partner |

The argument uses an arbitrary intermediate point. It requires no
finiteness, nearest neighbor or outer endpoint. For example, on the
rationals in their usual order take $p=0$ and move it in $S$ above all
rationals below $\sqrt{2}$, keeping the others in order. The partners
are exactly the rationals in $(0,\sqrt{2})$, with neither a first nor
a last partner.

## Comparison record

The sole locked, offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned exit 0, JSON success
and empty stderr. All seven input hashes were unchanged. The static check
counted 73 justifications, each with at most six atoms.

A separate enumeration on labelled carriers of sizes zero through five
checked 44,654 ordered pairs of partial orders with equal comparability.
Of 1,348,925 successful deletions, 317,384 had only left partners,
317,384 had only right partners and 714,157 had none. The check covered
62,130 strict intermediate points on each side, counted with their
orders, chain, deleted point and partner. Independent review of the
saved evidence remains pending. The comparison is closed.
