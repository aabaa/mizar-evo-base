# Simultaneous thresholds in two total orders

Let $R,S$ be total orders on $A$, with $a,b\in A$. A joint point is
a $z\in A$ with $a\le_R z$ and $b\le_S z$. Write $F(a,b)$ for the
existence of such a point. The article quantifies over points directly.
Every selection used below is supplied as a hypothesis.

## QF1 · Testing feasibility and losing it

[ThresholdFeasibility](src/threshold_feasibility.miz#L69) assumes that
$x$ is the $S$-maximum among points satisfying the $R$ threshold $a$.
Every joint point $z$ gives $b\le_S z\le_S x$. Conversely, if
$b\le_S x$, then $x$ itself is a joint point.

[Raise the threshold](src/threshold_feasibility.miz#L146) to
$a'\ge_R a$ with supplied selection $x'$. Applying the test twice and
using totality of $S$ gives

$$
F(a,b)\land\neg F(a',b)\quad\Longleftrightarrow\quad x'<_S b\le_S x.
$$

On loss, $x$ cannot still qualify at $a'$, since that would imply
$x\le_S x'$. Thus $a'\le_R x'$, together with $\neg(a'\le_R x)$,
forces $x<_R x'$. Nesting gives $x'\le_S x$, and the failed comparison
$x\le_S x'$ makes this strict. This recovers the strict change of
Base #176 in the loss case.

## QF2 · Independent selections

[JointMaximum](src/threshold_feasibility.miz#L275) also assumes a supplied
$R$-maximum $y$ among points meeting the $S$ threshold $b$. Its proof
uses the selection definitions directly. Every joint point $t$ satisfies
$t\le_R y$ and $t\le_S x$. Thus feasibility places both $x$ and $y$
in the joint region. Conversely, $a\le_R y$ makes $y$ a witness.

If $x=y$, this point meets both thresholds and bounds all joint points
in both orders. Conversely, a common maximum $t$ is itself joint, so
$x,y$ are joint too. Then $x\le_S t\le_S x$ and $t\le_R y\le_R t$.
Antisymmetry gives $x=t=y$.

[Strict opposition](src/threshold_feasibility.miz#L446) requires
feasibility. With both points joint and distinct, antisymmetry rules out
the reverse edges, giving $x<_R y$ and $y<_S x$. For a boundary example
take $0<_R1$ and $1<_S0$ with $a=1,b=0$. The selections are $x=1,y=0$
and the joint region is empty. Both strict inequalities reverse.

## Provenance and comparison

The [owner request](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8280938392)
uses [Base #176 at 79c84b6](https://github.com/aabaa/mizar-evo-base/blob/79c84b6edaf0b2d78740e74bdd0cf0d26e060d28/foundation/src/threshold_stability.miz#L5-L39).
The five relevant predicate declarations match that saved source verbatim.
Its source SHA-256 is
`cbcc1f7752e889c8fbb5fa83de553f7ea20af975470b23a6f2f2fc1204f7a731`.
Its successful comparison archive has SHA-256
`91d7e7cd92510705bb144ee85adb232a3c79548b30f64a45763cfaab714df158`.
No prior theorem is imported or replayed. QF2 does not cite QF1.
There is no general maximum existence or Pareto claim. PX1 remains stopped.

The single locked, offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` succeeded with exit 0
and empty stderr. All seven frozen inputs remained unchanged. The source
SHA-256 is `28900790ac76e815a9317758d120a5fc8fc65335c4c95fc94d1a4c37682fb85b`.
The static check counted at most six atoms in each of 111 justifications.
Separate finite checks covered 15,018 pairs of total orders on labelled
carriers of size zero through five. Independent audit and formal admission
remain pending.
