# AXU · Mixed shared attributes under union

[MixedAttributeUnion](src/attribute_union.miz#L62) fixes an arbitrary input
$U$. The supplied $R,S,T$ satisfy $xTy\iff(xRy\lor xSy)$ for all objects
$x,y$, where $xAy$ means membership of the ordered pair in $A$.
The proof uses predicates throughout and constructs no sets.

$$
\operatorname{sh}_A(y)\iff\forall u\in U\;uAy,\qquad
\operatorname{cl}_A(x)\iff\forall y\;(\operatorname{sh}_A(y)\Rightarrow xAy).
$$

## When an attribute becomes shared

Call $y$ [mixed](src/attribute_union.miz#L41) when all three conditions hold.

* Every $u\in U$ has $uRy$ or $uSy$, possibly both.
* Some $u\in U$ has $uRy$ and lacks $uSy$.
* Some $v\in U$ has $vSy$ and lacks $vRy$.

[Sharing](src/attribute_union.miz#L159) proves

$$
\operatorname{sh}_T(y)\land\neg\operatorname{sh}_R(y)\land\neg\operatorname{sh}_S(y)
\iff \operatorname{mixed}(R,S,U,y).
$$

The first condition is exactly sharing in $T$. Under this coverage,
failure of sharing in $S$ gives a row with only the $R$ edge.
Conversely, any such row refutes sharing in $S$. The other direction
of exclusivity follows by exchanging $R$ and $S$. [Apart](src/attribute_union.miz#L222)
shows that any two opposite witnesses are distinct, since equality
would transfer the first row's $R$ edge to the second. Thus empty and
singleton inputs admit no mixed attribute.

For instance, let $U$ consist of two different points $u,v$ and take
$uRy$ and $vSy$ as the only edges. A third point $x$ with empty rows
passes both factor closures because neither factor shares any attribute.
It fails the union closure at $y$. Adding a third input row with neither
edge would prevent sharing at $y$ despite the two exclusive rows.

## Which points are lost

Under **both** $\operatorname{cl}_R(x)$ and $\operatorname{cl}_S(x)$,

$$
\neg\operatorname{cl}_T(x)\iff
\exists y\;(\operatorname{mixed}(R,S,U,y)\land\neg xRy\land\neg xSy).
$$

[LossAt](src/attribute_union.miz#L260) identifies the two failure
conditions at the same $y$. A missing $T$ edge excludes both old edges.
Either old sharing test would force its edge at $x$. Thus any failed
$T$ test must be newly shared on both sides. Conversely, a mixed
attribute is shared in $T$, so missing both edges fails that test.

[Loss](src/attribute_union.miz#L321) writes the existential as the
negation of [ClearDef](src/attribute_union.miz#L54), which excludes
exactly the displayed conjunction at every $y$. [Find](src/attribute_union.miz#L325)
also proves the explicit existential consequence using `take y`.
[Refute](src/attribute_union.miz#L348) proves the reverse implication
for every supplied witness.

[Exclusive](src/attribute_union.miz#L83) proves that an $R$-only row
exists exactly when the $R$ column on $U$ fails inclusion in the $S$
column, using `take u`. If the two columns are inclusion-comparable
for each $y$, at least one exclusive direction is impossible.
[Stable](src/attribute_union.miz#L360) therefore preserves every point
passing both closures. The inclusion direction may vary with $y$.

## Dependency and comparison record

This original Base proof follows [Formal #39](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8289102925)
and the scope in [processor #30](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-8289118180).
The isolated comparison imports only `.relations` and `.subset`.
The three saved proofs have byte-identical SharedDef and PointDef
clauses. Their theorems are outside this import scope.

* [#182](https://github.com/aabaa/mizar-evo-base/blob/7528fb6101fe191228f8912d3ea383ff227435da/foundation/src/attribute_implication.miz#L5-L17)
  supplies the closure definition. [Test](src/attribute_union.miz#L238)
  derives its implication for any one attribute.
* [#188 AR1](https://github.com/aabaa/mizar-evo-base/blob/c9280b11efe74193ef5063d50e67a1b4ba2ef608/foundation/src/closure_edge_inclusion.miz#L112)
  excludes old shared attributes as causes of loss. [NewR and NewS](src/attribute_union.miz#L267)
  derive that step twice from Test and the two edge implications
  into $T$. No inclusion of arbitrary non-pair elements is assumed.
* [#191](https://github.com/aabaa/mizar-evo-base/blob/1bed2e59af1b74e512f388bfafd2504b20780d2e/foundation/src/attribute_intersection.miz#L69)
  projects a shared intersection column to both factors. For union
  [Larger](src/attribute_union.miz#L120) uses row coverage and column
  inclusion instead. AXU retains the universal exclusion and explicit
  witness convention of that proof.

The first and sole locked, offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned JSON success,
exit 0 and empty stderr. All seven input hashes were unchanged.
The structural check counted 71 justifications with at most six atoms.
Independent audit and formal admission remain pending.
