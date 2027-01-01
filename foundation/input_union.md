# N2M11 · Closure of two input groups

[InputUnionClosure](src/input_union.miz#L77-L86) fixes one relation $R$.
Its only hypothesis is the supplied membership law
$u\in W\iff(u\in U\lor u\in V)$ for all objects $u$.
Write $xRy$ for membership of the ordered pair in $R$. The predicates

$$
S_A(y)\iff\forall u\,(u\in A\Rightarrow uRy),\qquad
C_A(x)\iff\forall y\,(S_A(y)\Rightarrow xRy)
$$

describe sharing and point closure. All quantifiers range over objects.
No set of attributes or closure points is constructed.

## Which points are new?

Write $J(x)$ for holding every attribute shared by both groups.
Write $M_{A,B}(x,y)$ for $S_A(y)\land\neg S_B(y)\land\neg xRy$.
The [criterion](src/input_union.miz#L262-L274) is

$$
C_W(x)\land\neg C_U(x)\land\neg C_V(x)
\iff J(x)\land
(\exists y\,M_{U,V}(x,y))\land(\exists z\,M_{V,U}(x,z)).
$$

For example, suppose the attributes shared by $U$ are $p,q,r$ and
those shared by $V$ are $p,s$. A point holding $p,q$ and lacking
$r,s$ is new. One miss on each side suffices. If it also lacks $p$,
the two misses persist but the point fails the union test.

1. [Sharing and Identify](src/input_union.miz#L94-L181) restrict a
   shared column of $W$ to both groups and combine the rows back using
   the supplied membership law. Hence $S_W(y)\iff S_U(y)\land S_V(y)$
   and $C_W(x)\iff J(x)$.
2. [Split and Swap](src/input_union.miz#L184-L260) separate each group's
   tests into the joint tests and its exclusive tests. Thus $C_U(x)$
   means $J(x)$ and no $M_{U,V}(x,y)$, and likewise for $V$.
   The theorem writes each existential as the negation of the universal
   exclusion [covers_only](src/input_union.miz#L47-L60).
3. [Nonholder and Opposite](src/input_union.miz#L277-L329) show that any
   such $y,z$ differ because $U$ shares $y$ and fails to share $z$.
   Failure of sharing gives a row in $V$ lacking $y$ and a row in $U$
   lacking $z$. [Witnesses](src/input_union.miz#L331-L370) proves the
   explicit [paired existential](src/input_union.miz#L69-L75) by keeping
   $y$ fixed while finding $z$. This step needs only the two misses.

## Comparable sharing predicates

If $S_U(y)\Rightarrow S_V(y)$ for every $y$, then $U$ has no exclusive
test. [Vacuous and Comparable](src/input_union.miz#L374-L416) give
$C_W(x)\iff C_U(x)$ for every $x$. The reverse inclusion gives
$C_W(x)\iff C_V(x)$. Equality of sharing predicates gives both.
This includes empty groups, which share every attribute, and allows
overlap between groups. No inclusion between the groups is assumed.

## Dependencies and scope

This original Base proof follows [Formal #39, item 11](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8289282210).
The isolated comparison derives the needed steps locally from established
definitions. No unmerged theorem is assumed.

- [#182 AC1/AC2](https://github.com/aabaa/mizar-evo-base/blob/7528fb6101fe191228f8912d3ea383ff227435da/foundation/src/attribute_implication.miz#L5-L44)
  supplies the two point tests, reverse attribute inclusion and both joint
  predicates. Identify realizes AC2's joint test at the supplied $W$.
  Vacuous uses AC1's inclusion direction with the arguments reversed
  when $U$ shares fewer attributes.
- [#191 AI1/AI2](https://github.com/aabaa/mizar-evo-base/blob/1bed2e59af1b74e512f388bfafd2504b20780d2e/foundation/src/attribute_intersection.miz#L181-L308)
  supplies the same sharing and closure definitions and the guarded
  exclusive-test argument used in Split. Witnesses applies its
  exclusion argument twice at one point. Here the relation stays fixed
  while the inputs vary. AXU instead unions two relations at fixed input,
  where different rows may use different relations.

The first and sole locked, offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` succeeded with exit 0 and
empty stderr. All seven input hashes were unchanged. The structural
check counted 85 justifications with at most six atoms each.
Independent audit and formal admission remain pending.
