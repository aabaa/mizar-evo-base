# The least product containing both lexicographic intervals

[MinimumLexProductEnvelope](src/minimum_lex_product_envelope.miz#L163-L178)
is an original Base result for N11M07. Let $R,S$ be total orders on $A,B$.
Take $(a,u),(b,v)\in A\times B$ with $a\le_R b$ and $u\le_S v$.
Write $I=[a,b]_R$, $J=[u,v]_S$ and $P=I\times J$. Let $L$ and $M$ be the
closed intervals between those points with first and second priority,
respectively. Both store pairs in the order $(x,y)$.

For $U=L\cup M$, put $X=\pi_1 U$ and $Y=\pi_2 U$. The least Cartesian
product containing $U$ is $H=X\times Y$. Its factors and equality test are

| Endpoints | $X$ | $Y$ | $H$ | When $H=P$ |
| --- | --- | --- | --- | --- |
| $a<b$, $u<v$ | $A$ | $B$ | $A\times B$ | $I=A$ and $J=B$ |
| $a=b$, $u<v$ | $A$ | $J$ | $A\times J$ | $A=\{a\}$ |
| $a<b$, $u=v$ | $I$ | $B$ | $I\times B$ | $B=\{u\}$ |
| $a=b$, $u=v$ | $\{a\}$ | $\{u\}$ | $\{(a,u)\}$ | Always |

Strictness reduces to inequality under the two endpoint bounds. A tied
interval is a singleton by antisymmetry. Empty carriers admit no endpoints.

## Why the factors are forced

The [projections](src/minimum_lex_product_envelope.miz#L115-L134) quantify
over the given grid, which contains $U$ by [Grid](src/minimum_lex_product_envelope.miz#L726-L743).
Each $(x,y)\in U$ witnesses $x\in X$ and $y\in Y$, so $U\subseteq H$.
If $U\subseteq C\times D$, each witness for $x\in X$ gives $x\in C$
and each witness for $y\in Y$ gives $y\in D$. Thus $H\subseteq C\times D$
for arbitrary sets $C,D$. [Lift through Least](src/minimum_lex_product_envelope.miz#L745-L939)
prove both inclusions, decoding arbitrary members of the products.

[Endpoints](src/minimum_lex_product_envelope.miz#L292-L371) supplies a
witness for every point of the secondary carrier, even for adjacent endpoints.

| Hypothesis | Coordinate | Witness in the interval |
| --- | --- | --- |
| $a<b$ | $y\in B$, $u\le_S y$ | $(a,y)\in L$ |
| $a<b$ | $y\in B$, $y<_S u$ | $(b,y)\in L$ since $y\le_S v$ |
| $u<v$ | $x\in A$, $a\le_R x$ | $(x,u)\in M$ |
| $u<v$ | $x\in A$, $x<_R a$ | $(x,v)\in M$ since $x\le_R b$ |

The other comparison is strict in the priority coordinate. Consequently
[FirstFull](src/minimum_lex_product_envelope.miz#L942-L1062) gives
$\pi_1 M=X=A$ when $u<v$, and
[SecondFull](src/minimum_lex_product_envelope.miz#L1063-L1183) gives
$\pi_2 L=Y=B$ when $a<b$. The union itself can be smaller than its least
product. On $A=B=\{0,1,2\}$ in increasing order with endpoints $(0,0)$
and $(1,1)$, both projections are full but $(2,2)$ lies in neither interval.

## Earlier results used in the proof

The article imports only relations and subset. It keeps the
[order, point, interval and union definitions](src/minimum_lex_product_envelope.miz#L5-L75)
of [Base #270](https://github.com/aabaa/mizar-evo-base/blob/ace169923cc27755db4cd14a188cb99a3263b474/foundation/src/lex_union_product_interval.miz#L5-L76)
and the [fits test](src/minimum_lex_product_envelope.miz#L98-L103) of
[Base #279](https://github.com/aabaa/mizar-evo-base/blob/63fa87878845ac9d44c0d39202a4ae6dd0ed331d/foundation/src/lex_interval_inclusion.miz#L146-L184).
The order and endpoint hypotheses agree with both articles. The remaining
equalities name sets. The needed results are derived locally.

1. [Project](src/minimum_lex_product_envelope.miz#L210-L284) retains
   [#270's priority bounds and tie argument](https://github.com/aabaa/mizar-evo-base/blob/ace169923cc27755db4cd14a188cb99a3263b474/foundation/src/lex_union_product_interval.miz#L202-L273).
   [Pairs](src/minimum_lex_product_envelope.miz#L423-L546) applies these at
   lines 457 and 496. [Members and Intersection](src/minimum_lex_product_envelope.miz#L560-L676)
   recover $P=L\cap M$. Lines 952 and 1073 use the extension of
   [#270's boundary construction](https://github.com/aabaa/mizar-evo-base/blob/ace169923cc27755db4cd14a188cb99a3263b474/foundation/src/lex_union_product_interval.miz#L349-L428)
   to all secondary points.
2. Put $F=(a=b\lor J=B)$ and $G=(u=v\lor I=A)$.
   [FirstClear and SecondClear](src/minimum_lex_product_envelope.miz#L678-L718)
   derive the directions $F\Rightarrow L\subseteq M$ and
   $G\Rightarrow M\subseteq L$ of #279. At [line 1196](src/minimum_lex_product_envelope.miz#L1196),
   $u=v$ gives $U=L$, so $X\subseteq I$. Each $x\in I$ occurs at $(x,u)\in P$.
   At [line 1304](src/minimum_lex_product_envelope.miz#L1304), $a=b$ gives
   $U=M$, so $Y\subseteq J$. Each $y\in J$ occurs at $(a,y)\in P$.
3. [ExactUnion](src/minimum_lex_product_envelope.miz#L1427-L1534) recovers
   [#270's union criterion](https://github.com/aabaa/mizar-evo-base/blob/ace169923cc27755db4cd14a188cb99a3263b474/foundation/src/lex_union_product_interval.miz#L159-L170)
   in its equivalent endpoint form. Line 1435 uses both inclusions to turn
   the union into the intersection. Conversely $U=P$ forces $X\subseteq I$
   and $Y\subseteq J$ by Minimal. Each strict step forces the opposite
   interval to cover its carrier by FirstFull or SecondFull.
4. Since $P\subseteq U\subseteq H$, equality $H=P$ gives $U=P$.
   If $U=P$, then $P$ itself competes, so leastness gives $H\subseteq P$.
   [Exact uses ExactUnion at line 1601](src/minimum_lex_product_envelope.miz#L1536-L1602)
   to conclude

$$
H=P\iff (a=b\lor J=B)\land(u=v\lor I=A).
$$
