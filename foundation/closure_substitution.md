# N3M02 · Adding a new point of the join to one input

[ClosurePointSubstitution](src/closure_substitution.miz#L98-L114) is an
original Base result for [Formal #39, item 2](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8290531160).
Fix a relation $R$ and write $xRy$ for membership of the ordered pair in
$R$. For any supplied group $B$, write

$$
S_B(y) \iff \forall u\,(u\in B\Rightarrow uRy),\qquad
C_B(x) \iff \forall y\,(S_B(y)\Rightarrow xRy).
$$

Supply $W=U\cup V$, a point $p$ satisfying $C_W(p)$, $\neg C_U(p)$ and
$\neg C_V(p)$, and $A=U\cup\{p\}$. The theorem constructs no sets.
Inclusions and equalities between predicates are pointwise.

## What changes

[Filter and Loss](src/closure_substitution.miz#L196-L261) give

$$
\begin{aligned}
S_A(y)&\iff S_U(y)\land pRy,\\
S_U(y)\land\neg S_A(y)&\iff S_U(y)\land\neg S_V(y)\land\neg pRy.
\end{aligned}
$$

The extra row must pass each surviving test. Any attribute shared by both
groups is shared by $W$, so $p$ already has it. Thus every loss is
exclusive to $U$. An exclusive attribute held by $p$ survives.

[Complete and Gaps](src/closure_substitution.miz#L264-L302) show that
$p$ misses an exclusive test on each side. Otherwise the joint tests
and the covered exclusive tests would give the corresponding individual
closure. [Opposite and Witnesses](src/closure_substitution.miz#L305-L367)
keep the first miss $y$ fixed while finding the second $z$. The
[explicit pair](src/closure_substitution.miz#L346-L356) certifies a real
loss $y$ from $U$ and a $V$-only miss $z$ which stays exclusive to $V$
against $A$. The attributes differ because $U$ shares $y$ and fails to
share $z$.

[Strict](src/closure_substitution.miz#L403-L428) proves $C_U\subsetneq C_A$.
Every $A$ test is a $U$ test. The point $p$ passes every $A$ test and
fails $C_U$. [Unchanged and Joined](src/closure_substitution.miz#L431-L517)
show that $S_A(y)\land S_V(y)$ is exactly $S_W(y)$. The new joint point
predicate therefore equals $C_W$, as does $C_T$ for any supplied
$T=A\cup V$.

For example, let the shared attributes of $U$ and $V$ be
$\{c,d,y\}$ and $\{c,z\}$ respectively. If $p$ holds $c,d$ and lacks
$y,z$, adding it to $U$ leaves $c,d$. The only joint requirement is
still $c$.

## Exact dependencies

The comparison has one candidate module. It repeats the needed predicate
definitions verbatim and derives the used implications locally.

* [Base #199](https://github.com/aabaa/mizar-evo-base/blob/09cf89a17641126540baae272cb1ebc1a585bc1c/foundation/src/input_union.miz#L94-L181)
  supplies the union law and joint tests. [Sharing](src/closure_substitution.miz#L122-L192)
  applies the law first at $W$ and later at $T$. [Identify](src/closure_substitution.miz#L443-L484)
  transfers matching columns to matching point tests. The sufficient
  direction of [Split](https://github.com/aabaa/mizar-evo-base/blob/09cf89a17641126540baae272cb1ebc1a585bc1c/foundation/src/input_union.miz#L210-L228)
  and the [paired witness argument](https://github.com/aabaa/mizar-evo-base/blob/09cf89a17641126540baae272cb1ebc1a585bc1c/foundation/src/input_union.miz#L303-L370)
  give the two original misses. The new pair records their fate under addition.
* [Base #182](https://github.com/aabaa/mizar-evo-base/blob/7528fb6101fe191228f8912d3ea383ff227435da/foundation/src/attribute_implication.miz#L5-L44)
  supplies sharing, point closure, inclusion, reversed attributes and the
  AC2 joint predicates. [ApplyPoint and Lift](src/closure_substitution.miz#L370-L402)
  specialize [AC1](https://github.com/aabaa/mizar-evo-base/blob/7528fb6101fe191228f8912d3ea383ff227435da/foundation/src/attribute_implication.miz#L139-L161)
  to $S_A\subseteq S_U$.

The stopped N2M02 deletion claims remain closed. This theorem uses the
two individual failures and joint success at the same supplied point.
It makes no claim about deleting a member or comparing two removals.

## Saved comparison

The only locked, offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` reported success, exit 0
and empty stderr. All seven input hashes stayed unchanged. The static
check counted 114 justifications with at most six atoms each.
Independent saved-evidence audit and formal admission remain pending.
