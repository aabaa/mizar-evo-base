# N7M08 · Threshold selection on a restricted domain

[ThresholdRestriction](src/threshold_restriction.miz#L67) fixes two total
orders $R,S$ on $A$, a threshold $a$ and a candidate $x$ with
$a\le_R x$. A permitted domain satisfies $a,x\in D\subseteq A$.
Both comparisons use the original orders. Only competitors in $D$
participate in the selection.

Write $I=\{z\in A\mid a\le_R z\text{ and }x<_S z\}$. The theorem gives
the following conclusions.

* [Selection](src/threshold_restriction.miz#L124) holds for $x$ in $D$
  exactly when every point of $I$ lies outside $D$. If $x<_S a$, then
  $a\in I$ by reflexivity of $R$. Every permitted domain must keep $a$,
  so [none can select $x$](src/threshold_restriction.miz#L263).
* [Retention](src/threshold_restriction.miz#L279) holds for any original
  selection $y$ still in $D$. Every remaining eligible competitor was
  already bounded by $y$. Thus $y$ is still selected, and antisymmetry
  makes any selection in $D$ equal to $y$.
* [Greatest domain](src/threshold_restriction.miz#L352) applies to a
  supplied $M=A\setminus I$. If $a\notin I$, then $M$ keeps $a$ and
  $x$, since $x$ cannot strictly improve on itself. It selects $x$, and
  every permitted domain selecting $x$ is contained in $M$. The
  [membership law](src/threshold_restriction.miz#L63) specifies the
  supplied set. The proof assumes no finiteness or general existence of
  selections.

For example, let both orders increase along $0,1,2,3$. At $a=1$, removing
$3$ makes $x=2$ win. The greatest such domain is $\{0,1,2\}$, including
the infeasible point $0$. Moving the threshold alone on the original
carrier cannot select $2$, because whenever $2$ is eligible so is $3$.

## Use of Base #176

The [prior source](https://github.com/aabaa/mizar-evo-base/blob/79c84b6edaf0b2d78740e74bdd0cf0d26e060d28/foundation/src/threshold_stability.miz)
agrees with the saved and published copies of [#176](https://github.com/aabaa/mizar-evo-base/pull/176).
The seven frozen inputs leave room for one candidate article alongside
the two Base leaves. The proof therefore derives the needed facts locally
from the [same definitions](src/threshold_restriction.miz#L5) at lines
5–42. Applying the old theorem directly on $D$ would require orders
supported on $D\times D$, whereas $R,S$ here have carrier $A$.

| #176 source lines | Local derivation and use |
| --- | --- |
| 31–39, 86–100, eligibility and the selection bound | [AtPoint](src/threshold_restriction.miz#L107) derives the bound for any competition domain at line 115. Lines 169, 310 and 334 apply it to exclusion and retention. |
| 14, 19–24, 40–41, 218–290, strict improvement and PX3 | [Higher](src/threshold_restriction.miz#L138) supplies a witness. [Criterion](src/threshold_restriction.miz#L152) lifts competitors to $A$ at 182–188 to use totality of $S$. Lines 213–262 translate witnesses to ambient improvers. Lines 273 and 275 use the criterion for impossibility and the equivalence. |
| 19–24, 150–170, uniqueness by opposite bounds | [Unique](src/threshold_restriction.miz#L318) obtains the two comparisons at 328 and 336, then applies antisymmetry at 340–346. |

The new classification proves that the supplied complement works at
[417–419](src/threshold_restriction.miz#L417) and that it contains
every successful restriction at [431–465](src/threshold_restriction.miz#L431).

## Local comparison

The first and only locked, offline verification on Base `966bd35` with
processor `b909a5f` exited 0. All seven input hashes were unchanged.
The structural count covers 80 justifications with at most six atoms
each. Supplemental enumeration covered 2,336,925 permitted cases across
15,018 labelled order pairs of sizes zero through five. Independent
audit and formal admission remain pending.
