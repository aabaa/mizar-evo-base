# B91 · When does a relation have an exact right factor?

[RelationalExactSolvability](src/relational_exact_solvability.miz#L48)
is an original Base draft. Write $aRb$ for $(a,b)\in R$ and follow
$R$ first in $R;X$. Fix $R\subseteq A\times B$ and $T\subseteq A\times C$.
Supply $Q\subseteq B\times C$ satisfying

$$
bQc \iff b\in B \land c\in C \land \forall z\,(zRb\Rightarrow zTc).
$$

The following conditions are equivalent.

1. Some $X\subseteq B\times C$ satisfies $R;X=T$.
2. $R;Q=T$.
3. For every $aTc$ there is a $b\in B$ with $aRb$ and $bQc$.

[The equation](src/relational_exact_solvability.miz#L29) compares
membership in $T$ with existence of a two-edge path for all endpoints.
The product bounds ensure both sides consist entirely of pairs.
The guard `X in {X}` in [the existential](src/relational_exact_solvability.miz#L43)
lets the proof use the witness locally. It holds for every set.

## Proof

**1 implies 3.** Fix a solution $X$ and an edge $aTc$. Open a path
$aRb$, $bXc$. The bound on $X$ gives $c\in C$. For any $zRb$,
[use the same $b$](src/relational_exact_solvability.miz#L119) to reach
$c$ through $X$. The equation yields $zTc$. Hence $bQc$, and
[$b$ witnesses the required path](src/relational_exact_solvability.miz#L146).
Each argument concerns a single edge. No choice function is needed.

**3 implies 2.** Coverage gives a path through $Q$ for every target
edge. Conversely, given such a path, [apply the column test](src/relational_exact_solvability.miz#L168)
from $bQc$ to its first edge $aRb$. This yields $aTc$.

**2 implies 1.** [Take $X=Q$](src/relational_exact_solvability.miz#L220).
The supplied bound and the equation give both requirements.

For example, if $R=\{(0,b),(1,b)\}$ and $T=\{(0,c)\}$, then $1Rb$
and the missing edge $(1,c)$ rule out $bQc$. Thus $(0,c)$ has no
witness and no solution exists. If $T$ is empty, coverage is vacuous
and $Q$ always solves the equation.

## Local comparison

Only the parent modules `relations` and `subset` are imported. The
screen of 328 saved comparisons in 85 series found no prior equivalent
target. B85 concerns the greatest solution of an inclusion. Its proof
and construction were neither imported nor rerun.

| Item | Identity |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Module SHA-256 | `400a51e896eb9cf543da705b4f53b5efb4453c7f81cc06a8d5995825ca8030d9` |
| Statement SHA-256 | `638e3505c71d07297fe886caf7ec480373d2a17cf8e9f38c2085999aee5d0521` |

Comparison 001 was the sole run. Locked, offline metadata and verification
both exited 0 with empty stderr. Verification returned `success=true`.
All seven inputs were preserved and matched across four hash snapshots.
The fixed processor has a six-atom limit. No per-step trace was available.

Independent finite checks covered all relations on carrier sizes from
zero to three with total size at most seven. Of 17,915 pairs $(R,T)$,
5,001 admitted an exact solution. The checks also tracked 40,153
middle witnesses across all solutions.

Local draft pending independent review. No replay, Kernel or pin change,
Gate run or admission.
