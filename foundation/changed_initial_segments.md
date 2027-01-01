# Which points change sides of an initial segment?

[ChangedInitialSegments](src/changed_initial_segments.miz#L136) is an original
Base candidate for [N4M05, item 5](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8291936260).
Let $R,S$ be partial orders on $A$ with the same comparable pairs of distinct
points. Let $C\subseteq A$ be an $R$-chain and $p\in C$. Suppose every
distinct pair in $C\setminus\{p\}$ has the same direction in both orders.

Write $I_R=\{x\in C:xRp\}$ and $I_S=\{x\in C:xSp\}$. The proof uses
[pointwise inclusion and membership in the symmetric difference](src/changed_initial_segments.miz#L113).
Both segments include $p$. A [partner](src/changed_initial_segments.miz#L74)
is a distinct member of $C$ whose direction relative to $p$ reverses.

| Partners in the original order $R$ | Inclusion | $I_R\mathbin{\triangle}I_S$ |
| --- | --- | --- |
| Some $q<_R p$ reverses | $I_S\subsetneq I_R$ | All left partners, exactly $I_R\setminus I_S$ |
| Some $p<_R q$ reverses | $I_R\subsetneq I_S$ | All right partners, exactly $I_S\setminus I_R$ |
| No partner | $I_R=I_S$ | Empty |

The difference is **$R$-convex in $C$**. If $x,y$ change membership and
$xRtRy$ with $t\in C$, then $t$ changes membership too. No adjacency,
endpoint of the difference, or finiteness is required.

## How the prior conditions enter

The isolated comparison imports only Base relations and subset. The proof
derives the needed parts of both earlier arguments locally.

| Archived Base source | Use in this proof |
| --- | --- |
| [#198, lines 2–82 and 89–95](https://github.com/aabaa/mizar-evo-base/blob/c77cc51db6573cd149bacb7e138ab438596e7c22/foundation/src/chain_one_deletion.miz#L2) and [#204, lines 92–111](https://github.com/aabaa/mizar-evo-base/blob/a245afe21da9b245c2bdf08446bacdf1c6d2f400/foundation/src/reversal_localization.miz#L92) | [Lines 2–111](src/changed_initial_segments.miz#L2) keep the chain, distinctness, reversal, deletion and side tests. |
| [#198, lines 179–184, 194–196 and 204–205](https://github.com/aabaa/mizar-evo-base/blob/c77cc51db6573cd149bacb7e138ab438596e7c22/foundation/src/chain_one_deletion.miz#L179) | [Agreement, lines 179–201](src/changed_initial_segments.miz#L179) turns a shared direction into both directional equivalences by antisymmetry. |
| [#204, lines 169–281](https://github.com/aabaa/mizar-evo-base/blob/a245afe21da9b245c2bdf08446bacdf1c6d2f400/foundation/src/reversal_localization.miz#L169) | [Orient through Side, lines 204–316](src/changed_initial_segments.miz#L204) exclude partners on opposite sides. Such partners would survive deletion with opposite directions by transitivity. |
| [#204, lines 283–347](https://github.com/aabaa/mizar-evo-base/blob/a245afe21da9b245c2bdf08446bacdf1c6d2f400/foundation/src/reversal_localization.miz#L283) | [Interval, lines 319–395](src/changed_initial_segments.miz#L319) uses agreement on the surviving pair $q,t$ at lines 336–341. If $q<_R t<_R p$, then $pSqSt$. If $p<_R t<_R q$, then $tSqSp$. Either way $t$ reverses. |
| [#198, lines 130–146 and 164–182](https://github.com/aabaa/mizar-evo-base/blob/c77cc51db6573cd149bacb7e138ab438596e7c22/foundation/src/chain_one_deletion.miz#L130) | [Lines 155–171](src/changed_initial_segments.miz#L155) and [429–445](src/changed_initial_segments.miz#L429) transfer the comparison of distinct $p,x$ from $R$ to $S$. Antisymmetry fixes one direction per order. |

## From partners to segments

[AtP and Classify](src/changed_initial_segments.miz#L399) handle $p$ by
reflexivity. For every other member, losing membership is equivalent to
being a left partner, and gaining membership to being a right partner.
[Exact](src/changed_initial_segments.miz#L454) includes objects outside
$C$, for which both predicates are false. [Nested and Strict](src/changed_initial_segments.miz#L470)
use the absence of one side to prove inclusion. Any partner witnesses
failure of the opposite inclusion. With no partner both inclusions hold,
including when $C=\{p\}$.

For [convexity](src/changed_initial_segments.miz#L539), take changed
$x,y$ and $xRtRy$. The two partners cannot straddle $p$, so $t\ne p$.
If $yRp$, then $tRp$ and we use the interval from $x$ to $p$.
Otherwise $pRx$, so $pRt$ and we use the interval from $p$ to $y$.
[Lines 601–630](src/changed_initial_segments.miz#L601) handle equality
with the relevant endpoint before applying the strict intermediate result.

## Saved comparison

The sole locked, offline comparison used Base
`966bd357269e7e20ad62211fa444f634ef034749` and processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. It returned exit 0, JSON
success and empty stderr. All seven input hashes were unchanged. The
static count covered 150 justifications with at most six atoms each.

A separate enumeration of labelled carriers of sizes zero through five
checked 44,654 order pairs and 1,348,925 successful deletions. There
were 317,384 cases of each strict inclusion and 714,157 equalities.
The convexity check covered 9,408 strict intermediate occurrences and
998,380 endpoint occurrences. The comparison is closed. Independent
review of the saved evidence is pending.
