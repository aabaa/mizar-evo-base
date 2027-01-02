# Comparing the two closed lexicographic intervals

[LexIntervalInclusion](src/lex_interval_inclusion.miz#L169-L184) is an original Base result for N10M06.
Take total orders $R,S$ on $A,B$ and endpoints $(a,u),(b,v)$ in $A\times B$
with $a\le_R b$ and $u\le_S v$. Write $I=[a,b]_R$, $J=[u,v]_S$ and
$P=I\times J$. Let $L$ be the closed interval with first-coordinate
priority and $M$ the one with second-coordinate priority. Both contain
points encoded as $(x,y)$.

## Two tests give four cases

The [fits predicate](src/lex_interval_inclusion.miz#L146-L151) tests
whether the priority endpoints coincide or the other interval covers its carrier.
Write $F$ for $a=b\lor J=B$ and $G$ for $u=v\lor I=A$. Then

$$
L\subseteq M \iff F,\qquad M\subseteq L \iff G.
$$

| $F$ | $G$ | Comparison | Product | Nonempty differences |
| --- | --- | --- | --- | --- |
| Yes | Yes | $L=M$ | $P=L=M$ | Neither |
| Yes | No | $L\subsetneq M$ | $P=L$ | $M\setminus L$ |
| No | Yes | $M\subsetneq L$ | $P=M$ | $L\setminus M$ |
| No | No | Incomparable | $P$ is proper in both | Both |

Here proper inclusion means inclusion with failure of the reverse inclusion.
[Mutual inclusion gives equality](src/lex_interval_inclusion.miz#L1102-L1144).
If both axes collapse, $P=L=M=\{(a,u)\}$. If just the first collapses,
$L=P$ and equality requires $A=\{a\}$. If just the second collapses,
$M=P$ and equality requires $B=\{u\}$. Empty carriers admit no endpoints.

## Proof and use of the earlier articles

The article imports only the relations and subset modules. It uses the
[same nine definitions](src/lex_interval_inclusion.miz#L5-L69) and the same
two order and endpoint hypotheses as
[Base #252](https://github.com/aabaa/mizar-evo-base/blob/595c7e2963149621df20269c79f952491b54c447/foundation/src/lex_product_intervals.miz#L5-L87)
and [Base #270](https://github.com/aabaa/mizar-evo-base/blob/ace169923cc27755db4cd14a188cb99a3263b474/foundation/src/lex_union_product_interval.miz#L77-L170).
The remaining hypotheses simply name the five sets. The needed prior claims
are proved locally.

1. [Project and Build](src/lex_interval_inclusion.miz#L216-L461) reproduce
   [#270's projection and slice construction](https://github.com/aabaa/mizar-evo-base/blob/ace169923cc27755db4cd14a188cb99a3263b474/foundation/src/lex_union_product_interval.miz#L202-L446).
   An obstruction consists of a priority interval with interior or adjacent
   endpoints and a point outside the other interval in its carrier.
   [Distinct and Coverage](src/lex_interval_inclusion.miz#L469-L574)
   use antisymmetry and extensionality to reduce these conditions to distinct
   priority endpoints and failure of full coverage. Hence the first
   obstruction is $\neg F$ and the second is $\neg G$.
2. [Pairs](src/lex_interval_inclusion.miz#L633-L740) applies Project in
   both orientations. Membership in $L$ forces $x\in I$, and membership in
   $M$ forces $y\in J$. Conversely the two coordinate bounds imply both
   lexicographic tests at both ends. [Members and Intersection](src/lex_interval_inclusion.miz#L754-L870)
   decode arbitrary grid points and recover #252's $P=L\cap M$.
   The two implications in [SidesDef](src/lex_interval_inclusion.miz#L158-L167)
   retain which priority can leave $P$.
3. Without the first obstruction every member of $L$ lies in $P$.
   [FirstClear](src/lex_interval_inclusion.miz#L896-L915) substitutes the
   intersection identity to get membership in $M$. [SecondClear](src/lex_interval_inclusion.miz#L1011-L1030)
   uses the same identity in the reverse direction.
4. With an obstruction, [ExtraFirst](src/lex_interval_inclusion.miz#L916-L977)
   or [ExtraSecond](src/lex_interval_inclusion.miz#L1031-L1092) applies Build
   and takes the ordered pair. The exterior coordinate excludes the pair from
   $P$. Substituting $P=L\cap M$ excludes it from the opposite interval.
   [Exclude](src/lex_interval_inclusion.miz#L576-L606) rules out that direction
   of inclusion. [The final step](src/lex_interval_inclusion.miz#L1145-L1158)
   combines the two separate witnesses when both tests fail.

## Explicit witnesses

For $\neg F$, choose $y\in B\setminus J$. For $\neg G$, independently
choose $x\in A\setminus I$. Use any strict interior point $r$ of $I$ or
$s$ of $J$ when available. Otherwise the priority endpoints are adjacent.

| Difference | Exterior coordinate | Interior available | Adjacent endpoints |
| --- | --- | --- | --- |
| $L\setminus M$ | $y<_S u$ | $(r,y)$ | $(b,y)$ |
| $L\setminus M$ | $v<_S y$ | $(r,y)$ | $(a,y)$ |
| $M\setminus L$ | $x<_R a$ | $(x,s)$ | $(x,v)$ |
| $M\setminus L$ | $b<_R x$ | $(x,s)$ | $(x,u)$ |

A strict interior coordinate wins both comparisons. At an endpoint there
is one tie. For example, $y<_S u\le_S v$ gives $y\le_S v$ at $b$.
For $A=B=\{0,1,2\}$ in increasing order with endpoints $(0,1),(1,2)$,
the construction gives $(1,0)\in L\setminus M$ and $(2,1)\in M\setminus L$.
