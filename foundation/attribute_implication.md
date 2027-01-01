# AC1 and AC2 · Implication and the join of point closures

[AttributeImplicationAndJoin](src/attribute_implication.miz#L61) is an
original Base proof. For arbitrary sets $R,U,V$, write $xRy$ for
`ordered_pair(x,y) in R`. Both points and attributes range over all objects.

$$
F_U(y) \iff \forall u\,(u\in U\Rightarrow uRy),\qquad
P_U(x) \iff \forall y\,(F_U(y)\Rightarrow xRy).
$$

Inclusion between predicates means pointwise implication. In particular,
$F_\varnothing$ holds everywhere. If no attribute is common to $U$,
$P_U$ holds everywhere. Neither case needs a universal set.

## AC1 · Testing implication on the input

The [criterion](src/attribute_implication.miz#L90) is

$$
P_U\subseteq P_V
\iff (\forall u\in U\, P_V(u))
\iff F_V\subseteq F_U.
$$

Every $u\in U$ passes $P_U$, so inclusion gives the middle test.
If every such $u$ passes $P_V$, each attribute shared by $V$ occurs
on every row in $U$. This gives the reverse inclusion of attributes.
It suffices because a point passing all $U$ tests then passes every
$V$ test.

[Failure](src/attribute_implication.miz#L165) yields an explicit pair
$u\in U$ and $y$ with $F_V(y)$ and $\neg uRy$. Without such a pair,
each $F_V(y)$ would imply $F_U(y)$. [Any supplied pair](src/attribute_implication.miz#L202)
with these properties refutes inclusion, since $u$ passes $P_U$ and
fails $P_V$ at $y$.

## AC2 · The least closed upper bound

Define $F_{U\lor V}(y)\iff F_U(y)\land F_V(y)$ and
$J(x)=P_{U\lor V}(x)\iff\forall y\,(F_{U\lor V}(y)\Rightarrow xRy)$.

* [Containment](src/attribute_implication.miz#L234) follows because
  either input's point test covers every joint attribute.
* For [closedness](src/attribute_implication.miz#L261), let
  $H(y)\iff\forall z\,(J(z)\Rightarrow zRy)$. Every joint attribute
  satisfies $H$. Hence a point having all $H$ attributes passes $J$.
  Conversely, each $J$ point has all $H$ attributes by definition.
* For [leastness](src/attribute_implication.miz#L308), take any supplied
  $W$ with $P_U\subseteq P_W$ and $P_V\subseteq P_W$. AC1 applied twice
  makes every $F_W$ attribute a joint attribute. Thus $J\subseteq P_W$.

For example, let the only rows with edges be $a,b,c$, with distinct
attributes $p,q,r$ and respective rows $\{p,q\},\{p,r\},\{p\}$.
Take $U=\{a\}$ and $V=\{b\}$. The missing edge $(a,r)$ witnesses
failure of $P_U\subseteq P_V$. The only joint attribute is $p$, so
$c$ passes the joint test even though it fails both individual tests.

The proof uses no set representing a closure or its attributes. The
comparison is directional, unlike the equal-output replacement test
in [N8](https://github.com/aabaa/mizar-evo-base/pull/151). An existential
image would test whether some row has an edge. Here every row must have it.

## Local verification

The sole `mizar verify --locked --offline --message-format json` run
on Base `966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned JSON success,
exit 0 and empty stderr. The two Cargo manifests, lockfile, Foundation
`lib.rs`, `relations.miz`, `subset.miz` and the new module retained their
hashes. All 64 justifications used at most six atoms by static count.

An independent finite enumeration checked all 5,058 incidence tables
with zero to three points and zero to four attributes. It covered
305,169 input pairs and 2,418,749 triples including the candidate bound.
Independent review and formal admission remain pending.
