# PX2 and PX3 · Stability under stronger thresholds

[ThresholdStability](src/threshold_stability.miz#L44) takes two total
orders $R,S$ on the same carrier $A$. At a supplied threshold $a$ in $A$,
a point $x$ is eligible when $x\in A$ and $a\le_R x$. The threshold
selects $x$ when $x$ is eligible and every eligible $z$ satisfies
$z\le_S x$. All statements are pointwise. They require no finiteness
assumption and assert no general existence of a maximum.

## PX2 · When a selection changes

Suppose $a\le_R b$, and the selections at $a,b$ are $x,y$ respectively.
By [nesting](src/threshold_stability.miz#L70), $y$ was eligible at $a$,
so $y\le_S x$. If $x$ remains eligible at $b$, then $x\le_S y$ as well.
Antisymmetry gives $x=y$, including when the thresholds coincide.

[If the selections differ](src/threshold_stability.miz#L173), $b\le_R x$
fails. Since $b\le_R y$, transitivity rules out $y\le_R x$. Totality
gives $x<_R y$. Also $y<_S x$, since $x\le_S y$ would force equality.

## PX3 · Which thresholds select a point

[Selection at a](src/threshold_stability.miz#L218) is equivalent to
eligibility at $a$ and absence of any $z\in A$ with $x<_S z$ and
$a\le_R z$. A larger eligible point contradicts the bound. Conversely,
if an eligible $z$ fails $z\le_S x$, totality makes that very $z$ a
strictly larger competitor.

[For any supplied middle threshold](src/threshold_stability.miz#L293)
$a\le_R b\le_R c$, if both $a$ and $c$ select $x$, then $b$ selects
$x$. Eligibility follows from the selection at $c$. The selection at $a$
bounds every competitor still eligible at $b$.

For example, take increasing $R$ order $0,1,2,3,4,5$ and increasing $S$
order $0,1,2,4,5,3$. Thresholds $0,1,2$ all select $3$. Raising $2$ to
$4$ excludes $3$, leaving $5$ as the selection. The same point $5$ was
eligible at $2$, but $3$ then defeated it. The threshold and candidate
vary independently throughout. No common maximality test is used.

## Local verification

The sole locked, offline comparison succeeded with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` on Base
`966bd357269e7e20ad62211fa444f634ef034749`. The seven frozen inputs
were the two Cargo manifests, lockfile, Foundation `lib.rs`, the
`relations` and `subset` leaves, and this article. All 56 justifications
used at most six atoms by static count. Separately, finite checks
covered all 15,018 pairs of total orders on labelled carriers of sizes
zero through five. Independent audit and admission remain pending.
