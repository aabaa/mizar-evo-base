# How many classes can the tests miss?

[CoarseDomainUnion](src/coarse_domain_union.miz#L87) is an original Base
result for [N8M04](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8297347272).
Let $E$ be an equivalence relation on $A$ and $D\subseteq A$.
For two test domains use $D=D_1\cup D_2$. A pointwise test passes on
the union exactly when it passes on each domain. Overlap is harmless.

Write $H_R(U)$ for the points of $A$ whose $R$-class meets $U$, $L_R(U)$
for those whose class lies in $U$, and $\partial_R U=H_R(U)\setminus L_R(U)$.
Both sides of the test at $d$ use the same input $C_d=H_E(\{d\})=[d]_E$.

**The tests force equality for every coarsening exactly when they miss
at most one $E$-class.** The pointwise version of the condition is

$$
\forall x,y\in A\setminus H_E(D),\quad xEy.
$$

A single missed class may contain arbitrarily many points.

## A given coarsening

Suppose $F$ is an equivalence on $A$, $E\subseteq F$, and
$\partial_E C_d=\partial_F C_d$ for all $d\in D$.
If $E\ne F$, the [witness argument](src/coarse_domain_union.miz#L684)
gives $x,y\in A\setminus H_E(D)$ with $xFy$ and $\neg xEy$.
Thus their two distinct $E$-classes miss $D$. Every member of either
class lies in $[x]_F$ by inclusion and transitivity. This contradicts
the one-class condition, so under that condition $E=F$.

## A constructed coarsening

Start with any $a,b$ in distinct missed classes. The
[second clause](src/coarse_domain_union.miz#L789) has no input $F$.
It supplies the sets

$$
B=C_a\cup C_b,\qquad F'=E\cup(B\times B).
$$

The [edge calculation](src/coarse_domain_union.miz#L847) preserves every
old edge and adds exactly the two cross products $C_a\times C_b$ and
$C_b\times C_a$. In particular $(a,b)$ witnesses strict inclusion.
The square stays inside $A\times A$. Reflexivity follows from inclusion
and symmetry holds for both pieces. For
[transitivity](src/coarse_domain_union.miz#L996), a middle point in $B$
has both neighbors in $B$ since $B$ is a union of whole classes.
Outside $B$ both steps belong to $E$. Every $d\in D$ lies outside $B$,
so its class stays fixed and the boundary test passes.

For example, let the blocks be $\{a,b\},\{c\},\{d\}$ and take $D=\{a\}$.
The given relation could be $F=E$. Merging the last two blocks produces
a different passing $F'$. Adding $c$ to the tests forces equality for
every passing coarsening. With $D=\varnothing$ equality is forced precisely
when $E$ has at most one class, including the empty ground set.

## Use of Base #244

The source uses [CoarseBoundaryTestDomain at c9335b2](https://github.com/aabaa/mizar-evo-base/blob/c9335b22b4dd6faeef95079410bc71e2117df367/foundation/src/coarse_boundary_test_domain.miz#L69-L98).
Its hypotheses are the common square bound, reflexivity on $A$, symmetry
and transitivity for both relations, inclusion of $E$ in the coarsening,
and $D\subseteq A$. Lines 5–48 of #244 supply the definitions. Here
[loops_on](src/coarse_domain_union.miz#L7) names the same diagonal clause.
The bounded upper, lower and difference definitions are unchanged.
The seven-file comparison leaves no extra module slot, so the proof
derives the needed implications locally from these definitions.

| Lines in #244 | Use in this proof |
| --- | --- |
| 138–144, 146–476 | [Column and Criterion](src/coarse_domain_union.miz#L151) compute the singleton class. Each class has empty boundary for its own relation. Agreement forces the coarser class of the center inside the tested class, and inclusion gives equality. Equal classes give the converse. |
| 487–625 | [Actual](src/coarse_domain_union.miz#L533) uses the forward implication. If $xEd$ and $xFy$, then $yFxFd$, hence $yEd$ by the fixed column and $xEy$. [Symmetry](src/coarse_domain_union.miz#L658) excludes a hit at the other endpoint as well. |
| 652–685 | [Recover](src/coarse_domain_union.miz#L737) lifts the pair argument through the product bound to every member of $F$ and uses extensionality. The new witness step replaces full coverage. |
| 359–396, 440–476 | [Avoid and Same](src/coarse_domain_union.miz#L1105) establish unchanged columns for the constructed relation. [Test](src/coarse_domain_union.miz#L1180) applies the reverse implication only after proving equivalence and inclusion. |
