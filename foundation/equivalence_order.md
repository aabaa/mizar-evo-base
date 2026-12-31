# Detecting equivalence refinement with singleton tests

Let $E$ and $F$ be equivalence relations on the same set $A$. For
$R\in\{E,F\}$ and $U\subseteq A$, write

$$
H_R(U)=\{x\in A\mid \exists u\in U,\ xRu\},\qquad
L_R(U)=\{x\in A\mid \forall u\in A,\ xRu\Rightarrow u\in U\}.
$$

Both [cuts](src/equivalence_order.miz#L15) are bounded by $A$. Separation
gives existence and extensionality gives uniqueness.

[EquivalenceOrder](src/equivalence_order.miz#L41) proves the following
four conditions equivalent.

1. $E\subseteq F$.
2. For every $a\in A$, $H_E(\{a\})\subseteq H_F(\{a\})$.
3. For every $U\subseteq A$, $H_E(U)\subseteq H_F(U)$.
4. For every $U\subseteq A$, $L_F(U)\subseteq L_E(U)$.

## Proof

**From relation inclusion to both subset tests.** If $xEu$ witnesses
$x\in H_E(U)$, [keep the same witness](src/equivalence_order.miz#L68)
for $H_F(U)$. If $x\in L_F(U)$, every $E$-neighbor of $x$ is an
$F$-neighbor and hence belongs to $U$. This reverses the lower inclusion.

**From either subset test to singletons.** For the upper test, [take
$U=\{a\}$](src/equivalence_order.miz#L153). For the lower test, take
[$U=H_F(\{a\})$](src/equivalence_order.miz#L197). Symmetry of $F$
puts every $F$-neighbor of $a$ in $U$, so $a\in L_F(U)\subseteq L_E(U)$.
If $x\in H_E(\{a\})$, then $xEa$, hence $aEx$ by symmetry of $E$.
Thus $x\in U$.

**Recovering the relation.** For $x,a\in A$, the [singleton membership
test](src/equivalence_order.miz#L187) is exactly $xRa$. Take any
$p\in E$. The [product bound](src/equivalence_order.miz#L352) supplies
$x,a\in A$ with $p=(x,a)$. The inclusion at $a$ gives
$x\in H_E(\{a\})\subseteq H_F(\{a\})$, so $p\in F$.

For example, take equality for $E$ and the universal relation for $F$
on $A=\{a,b\}$ with $a\ne b$. For $U=\{a\}$ the upper cuts are
$\{a\}$ and $A$, while the lower cuts are $\{a\}$ and $\varnothing$,
respectively. Both inclusions can be strict. If $A=\varnothing$, both
relations are empty, the singleton test is vacuous and all cuts are empty.

## Scope and local evidence

This original Base proof compares two relations. B107 gives extrema for
one relation and B108 describes its boundary. Only their bounded vocabulary
is used here. The module imports [relations](src/relations.miz) and
[subset](src/subset.miz). No prior theorem is a premise.

One isolated locked, offline comparison passed with the six-atom bound
unchanged. All seven SHA-256 digests matched before and after verification.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Fixed executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Proof module | `3958ed437de157fdab48735234819eea7b6948a801974b87059b0f731e272128` |

Formal admission remains on HOLD under #474. All earlier STOP and
NO-RETEST decisions stand.
