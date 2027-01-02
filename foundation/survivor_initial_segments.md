# Initial segments at the points that remain

[SurvivorInitialSegments](src/survivor_initial_segments.miz#L153) is an original
Base candidate for [N6M12, item 12](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8294648146).
Let $R,S$ be partial orders on $A$ with the same comparable pairs of distinct
points. Let $C\subseteq A$ be an $R$-chain and $p\in C$. Suppose each distinct
pair in $C\setminus\{p\}$ has a common direction in $R$ and $S$.

Both inclusive segments $I_R(q)=\{x\in C:xRq\}$ and $I_S(q)=\{x\in C:xSq\}$
are taken in the full chain. Deletion only specifies which pairs must agree.
Write $D=I_R(p)\mathbin{\triangle}I_S(p)$. For every $q\in C\setminus\{p\}$,

$$
I_R(q)\mathbin{\triangle}I_S(q)=
\begin{cases}
\{p\} & q\in D,\\
\varnothing & q\notin D.
\end{cases}
$$

The affected points form an $R$-convex subset of $C$. If there is an affected
point, exactly one row of the table applies to **every** affected point.

| Position of affected $q$ | At $p$ | At $q$ |
| --- | --- | --- |
| $q<_R p$ and $p<_S q$ | $I_S(p)\subsetneq I_R(p)$ | $I_R(q)\subsetneq I_S(q)$ |
| $p<_R q$ and $q<_S p$ | $I_R(p)\subsetneq I_S(p)$ | $I_S(q)\subsetneq I_R(q)$ |

The result allows an empty change set, including $C=\{p\}$. It requires
neither adjacency nor finiteness.

## Proof and dependencies

The comparison imports only Base relations and subset. It derives the
needed prior facts locally. [AffectedDef](src/survivor_initial_segments.miz#L141)
tests failure of mutual inclusion at a distinct member $q$.
[ChangedDef](src/survivor_initial_segments.miz#L125) tests a single point's
membership in the symmetric difference.

| Saved source and inference | Use in this proof |
| --- | --- |
| [#219, lines 2–139](https://github.com/aabaa/mizar-evo-base/blob/0ec5464467c13540326d4c28c3a12f81f9a6042a/foundation/src/changed_initial_segments.miz#L2) and [#204, lines 2–116](https://github.com/aabaa/mizar-evo-base/blob/a245afe21da9b245c2bdf08446bacdf1c6d2f400/foundation/src/reversal_localization.miz#L2) | [Definitions](src/survivor_initial_segments.miz#L2) and [hypotheses](src/survivor_initial_segments.miz#L154) keep the original carrier, chain, deletion, reversal and segment predicates. |
| [#204, lines 127–281](https://github.com/aabaa/mizar-evo-base/blob/a245afe21da9b245c2bdf08446bacdf1c6d2f400/foundation/src/reversal_localization.miz#L127) | [Agreement through Side](src/survivor_initial_segments.miz#L205) use antisymmetry to recover both directional equivalences. Opposite-side partners would give opposite directions between survivors by transitivity. |
| [#204, lines 295–345](https://github.com/aabaa/mizar-evo-base/blob/a245afe21da9b245c2bdf08446bacdf1c6d2f400/foundation/src/reversal_localization.miz#L295) | [Interval](src/survivor_initial_segments.miz#L339) transfers a surviving edge between the partner and a strict intermediate point, then uses transitivity in $S$ to reverse that point too. |
| [#219, lines 399–536](https://github.com/aabaa/mizar-evo-base/blob/0ec5464467c13540326d4c28c3a12f81f9a6042a/foundation/src/changed_initial_segments.miz#L399) | [LinksAtP](src/survivor_initial_segments.miz#L431) transfers comparability once for both readings of the pair. [Exact](src/survivor_initial_segments.miz#L486) identifies $D$ with the partners. [Strict](src/survivor_initial_segments.miz#L540) uses the one-sided result to fix inclusion at $p$. |
| [#219, lines 537–632](https://github.com/aabaa/mizar-evo-base/blob/0ec5464467c13540326d4c28c3a12f81f9a6042a/foundation/src/changed_initial_segments.miz#L537) | [Convex](src/survivor_initial_segments.miz#L727) applies the same argument to affected endpoints via Partners. It excludes $t=p$, treats equality with an endpoint, then applies Interval from the farther endpoint. |

[Local](src/survivor_initial_segments.miz#L571) rules out a change at $x=q$
by reflexivity. For distinct $x,q$ away from $p$, Agreement rules it out.
Thus [Test](src/survivor_initial_segments.miz#L607) can decide each inclusion
at $q$ by testing $p$ alone. The two orders compare $p,q$ in exactly one
direction each, so a loss at $p$ gives a gain at $q$ and conversely.
[Match](src/survivor_initial_segments.miz#L695) combines the two tests with
Exact to obtain the affected set, including exclusion of $p$ and objects
outside $C$. [Opposite and Uniform](src/survivor_initial_segments.miz#L823)
combine Test with Strict. Two affected endpoints must both have the
direction opposite the unique strict inclusion at $p$.

## Comparison record

The sole locked, offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned exit 0, JSON success
and empty stderr. All seven inputs retained their hashes. The static
check counted 208 justifications with at most six atoms each.

A separate finite check covered all labelled carriers of sizes zero
through five. Across 1,348,925 successful deletions it found 892,336
unchanged survivor segments and 374,930 strict inclusions in each
direction. There were 106,164 deletions with multiple affected points.
The comparison is closed. Independent review of saved evidence is pending.
