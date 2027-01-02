# Minimal subchains that retain an initial segment difference

[MinimalOrderDifferenceSubchain](src/minimal_order_difference_subchain.miz#L187)
is an original Base candidate for [N8M11, item 11](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8297375190).
Let $R,S$ be partial orders on $A$ with the same comparable pairs of distinct
points. Let $C\subseteq A$ be an $R$-chain and $p\in C$. Each distinct pair
in $C\setminus\{p\}$ must have a common direction in both orders.

For $V\subseteq C$ and $q\in V$, the inclusive segment in the restricted
order is $I_R^V(q)=\{x\in V:xRq\}$, and likewise for $S$. Fix the original
region $D=I_R^C(p)\mathbin{\triangle}I_S^C(p)$ before choosing $V$. Then

$$
\bigl(\exists q\in V,\ I_R^V(q)\ne I_S^V(q)\bigr)
\quad\Longleftrightarrow\quad
p\in V\ \land\ V\cap D\ne\varnothing.
$$

The **inclusion-minimal** such $V$ are exactly $\{p,q\}$ for $q\in D$.
Each $q\in D$ is a distinct reversal partner of $p$. If $D$ is empty,
there is no preserving subchain. Empty and singleton subchains never
preserve a difference.

For any $q\in V\setminus\{p\}$, the segments at $q$ differ exactly when
$p\in V$ and $q\in D$. The strict directions below apply in every such
$V$, including the minimal pairs.

| Original positions | At $p$ in $V$ | At $q$ in $V$ |
| --- | --- | --- |
| $q<_R p$ and $p<_S q$ | $I_S^V(p)\subsetneq I_R^V(p)$ | $I_R^V(q)\subsetneq I_S^V(q)$ |
| $p<_R q$ and $q<_S p$ | $I_R^V(p)\subsetneq I_S^V(p)$ | $I_S^V(q)\subsetneq I_R^V(q)$ |

For example, take $a<_R b<_R p$ and $p<_S a<_S b$. Both $\{p,a\}$ and
$\{p,b\}$ are minimal. The first skips $b$ in the original chain.
No finiteness, adjacency or cover condition enters the proof.

## Derivation from the saved Base articles

Only relations and subset are imported. The article derives the needed
facts locally. [PreservesDef and MinimalDef](src/minimal_order_difference_subchain.miz#L148)
use failure of mutual inclusion at an endpoint in $V$ and quantify over
every $W\subseteq V$. [TouchesDef and PairDef](src/minimal_order_difference_subchain.miz#L181)
test the original change and reversal predicates on $C$.

| Saved definitions and inference lines | Use in N8M11 |
| --- | --- |
| [#219, 2–128 and 137–139](https://github.com/aabaa/mizar-evo-base/blob/0ec5464467c13540326d4c28c3a12f81f9a6042a/foundation/src/changed_initial_segments.miz#L2) and [#245, 2–128, 146–152 and 154–156](https://github.com/aabaa/mizar-evo-base/blob/f2135be7caae01f67d35513eb9fce7def2e91b05/foundation/src/survivor_initial_segments.miz#L2) | [Definitions](src/minimal_order_difference_subchain.miz#L2) and [hypotheses](src/minimal_order_difference_subchain.miz#L188) keep the carrier, chain, deletion, distinctness, partner, inclusion and change tests. |
| [#219, 149–317](https://github.com/aabaa/mizar-evo-base/blob/0ec5464467c13540326d4c28c3a12f81f9a6042a/foundation/src/changed_initial_segments.miz#L149) and [#245, 169–337](https://github.com/aabaa/mizar-evo-base/blob/f2135be7caae01f67d35513eb9fce7def2e91b05/foundation/src/survivor_initial_segments.miz#L169) | [Agreement through Side](src/minimal_order_difference_subchain.miz#L233) use antisymmetry to recover both implications on surviving pairs. Opposite-side partners would reverse a surviving pair by transitivity. |
| [#219, 397–507](https://github.com/aabaa/mizar-evo-base/blob/0ec5464467c13540326d4c28c3a12f81f9a6042a/foundation/src/changed_initial_segments.miz#L397) and [#245, 417–539](https://github.com/aabaa/mizar-evo-base/blob/f2135be7caae01f67d35513eb9fce7def2e91b05/foundation/src/survivor_initial_segments.miz#L417) | [AtP through Nested](src/minimal_order_difference_subchain.miz#L368) use reflexivity at $p$ and transfer comparability off the diagonal. Classify separates losses from gains. Exact identifies $D$ with the reversal partners. Side yields an inclusion at $p$. |
| [#245, 569–713](https://github.com/aabaa/mizar-evo-base/blob/f2135be7caae01f67d35513eb9fce7def2e91b05/foundation/src/survivor_initial_segments.miz#L569) | [Local](src/minimal_order_difference_subchain.miz#L492) excludes the diagonal by reflexivity and all other surviving rows by Agreement. [Test](src/minimal_order_difference_subchain.miz#L528) keeps Mirror and Away, adding the guard $p\in V$ to each possible failure. [Other](src/minimal_order_difference_subchain.miz#L633) combines both tests with Exact. |
| [#219, 508–535](https://github.com/aabaa/mizar-evo-base/blob/0ec5464467c13540326d4c28c3a12f81f9a6042a/foundation/src/changed_initial_segments.miz#L508) and [#245, 822–854](https://github.com/aabaa/mizar-evo-base/blob/f2135be7caae01f67d35513eb9fce7def2e91b05/foundation/src/survivor_initial_segments.miz#L822) | [KeepFirst and KeepSecond](src/minimal_order_difference_subchain.miz#L929) restrict the full inclusion. [Endpoints](src/minimal_order_difference_subchain.miz#L960) uses $q\in V$ to refute its converse at $p$, then uses $p\in V$ in Test to obtain the opposite direction at $q$. |

[Center](src/minimal_order_difference_subchain.miz#L670) tests the rows of
$V$ at $p$. A hit on $D$ refutes mutual inclusion. Without one, all rows
agree. [Criterion](src/minimal_order_difference_subchain.miz#L722) splits
a changed endpoint into $p$ and a survivor. Either forces both conditions,
and together the conditions give the endpoint $p$ itself.

[Reduce](src/minimal_order_difference_subchain.miz#L801) applies Criterion
again to $\{p,q\}\subseteq V$ for a retained $q\in D$. Minimality gives
the reverse inclusion, hence equality by extensionality. Conversely,
[MinimalPair](src/minimal_order_difference_subchain.miz#L865) applies
Criterion to an arbitrary preserving subset of the pair. It contains $p$
and a witness in $D$. Exact excludes $p$ as that witness, forcing $q$.

## Saved comparison

The sole locked, offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned exit 0, JSON success
and empty stderr. All seven input hashes stayed unchanged. The static
check counted 231 justifications with at most six atoms each.

The supplementary enumeration on labelled carriers of sizes zero through
five checked 7,317,278 subchains across 1,348,925 successful deletions.
It found 1,181,008 preserving cases and 749,860 minimal cases by comparing
actual segment differences across subsets. Each strict direction at a
survivor occurred 672,410 times. The comparison is closed. Independent
review of the saved evidence remains pending.
