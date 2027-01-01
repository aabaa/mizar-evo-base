# AI1 and AI2 · Common attributes of two relations

[CommonAttributeIntersection](src/attribute_intersection.miz#L45) takes
arbitrary supplied $R,S,T,U$. Write $xAy$ for membership of the ordered
pair in $A$. The [only hypothesis](src/attribute_intersection.miz#L22)
is $xTy\iff xRy\land xSy$ for all objects $x,y$. The same input $U$
is used throughout. For each $A$ write

$$
\operatorname{sh}_A(y)\iff\forall u\,(u\in U\Rightarrow uAy),\qquad
\operatorname{cl}_A(x)\iff\forall y\,(\operatorname{sh}_A(y)\Rightarrow xAy).
$$

These predicates quantify over objects. No attribute or closure set is
required. If $U$ is empty, every attribute is shared. If no attribute
is shared for a relation, every point passes its closure test.

## AI1 · Sharing and failure witnesses

[Projecting both edges](src/attribute_intersection.miz#L69) at each
$u\in U$ and pairing them again at that same $u$ gives

$$
\operatorname{sh}_T(y)\iff\operatorname{sh}_R(y)\land\operatorname{sh}_S(y).
$$

Thus a point passing both factor closures has both edges at every
$T$-shared attribute. [It passes the intersection test](src/attribute_intersection.miz#L140).

For $(A,B)=(R,S)$ and $(S,R)$ the two loss criteria are

$$
\operatorname{cl}_T(x)\land\neg\operatorname{cl}_A(x)
\iff
\operatorname{cl}_T(x)\land
\exists y\,(\operatorname{sh}_A(y)\land\neg\operatorname{sh}_B(y)\land\neg xAy).
$$

This specializes the loss argument of #188 to each projection of $T$.
A missing $A$ edge at an $A$-shared attribute refutes the $A$ test.
If $x$ passes the $T$ test, such an attribute cannot also be shared
in $B$. Otherwise the sharing law gives a required $T$ edge, whose
projection supplies the missing $A$ edge.

As in #188, the biconditionals encode the existential as the negation
of a universal exclusion. [OnlyDef](src/attribute_intersection.miz#L37)
excludes precisely the displayed conjunction at every $y$.
[Witnesses](src/attribute_intersection.miz#L270) additionally proves the
explicit existential for each failed exclusion. The same
[proof with a supplied witness](src/attribute_intersection.miz#L292)
is instantiated in both orders.

## AI2 · Exactly which checks remain

Write $C_{A,B}(x)$ for the test that $x$ has an $A$ edge to every
attribute shared in $A$ alone. Under $\operatorname{cl}_T(x)$,
[Remaining](src/attribute_intersection.miz#L181) proves each test
equivalent to its factor closure. In particular,

$$
C_{R,S}(x)\land C_{S,R}(x)
\iff\operatorname{cl}_R(x)\land\operatorname{cl}_S(x).
$$

If the two sharing predicates agree at every $y$, both exclusive tests
are [vacuous](src/attribute_intersection.miz#L245). Combining this with
the forward implication gives, for every $x$,

$$
\operatorname{cl}_T(x)\iff\operatorname{cl}_R(x)\land\operatorname{cl}_S(x).
$$

Equality of individual input rows is unnecessary. For example, let
$U=\{u,v\}$. Take the $R$ rows at $u,v$ to be $\{p,q\},\{p\}$ and
the $S$ rows to be $\{p\},\{p,q\}$, with distinct $p,q$. Only $p$
is shared in both relations, even though both input rows differ.

The guard matters. For $U=\{u\}$ let the sole $R$ edge be $uRp$
and the sole $S$ edge be $uSq$, with $p\ne q$. A different point
$x$ with empty rows passes the $T$ test and fails both factor tests.
No general relation monotonicity follows.

## Provenance and scope

This original Base proof follows [Formal #39, comment 8283376265](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8283376265).
The isolated module uses the identical SharedDef and PointDef of
[#188 AR](https://github.com/aabaa/mizar-evo-base/blob/c9280b11efe74193ef5063d50e67a1b4ba2ef608/foundation/src/closure_edge_inclusion.miz#L6-L18),
[#182 AC](https://github.com/aabaa/mizar-evo-base/blob/7528fb6101fe191228f8912d3ea383ff227435da/foundation/src/attribute_implication.miz#L5-L17)
and [#151 N8](https://github.com/aabaa/mizar-evo-base/blob/3b23c5c1441de53194710e5b80e8c6df1625e44a/foundation/src/attribute_closure.miz#L5-L17).
AC and N8 vary inputs. AR compares nested relations. Here $R$ and $S$
may be incomparable. No unmerged theorem is assumed.

The sole locked, offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned success, exit 0,
with empty stderr. All seven input hashes were unchanged. Static
inspection counted 60 justifications with at most six atoms each.
Independent audit and formal admission remain pending.
