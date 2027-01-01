# Which points enter the boundary when classes merge?

Let $E$ and $F$ be equivalences on the same set $A$, with $E\subseteq F$.
For $U\subseteq A$, write $H_R(U)$ for the points in $A$ whose $R$-class
meets $U$, and $L_R(U)$ for those whose whole class lies in $U$. Put
$D_R(U)=H_R(U)\setminus L_R(U)$.

[CoarsenedEquivalenceBoundary](src/coarsened_equivalence_boundary.miz#L44)
proves $D_E(U)\subseteq D_F(U)$. A point $x\in A$ enters the boundary
exactly in the following two cases.

| Fine class $[x]_E$ | What the coarse class $[x]_F$ gains |
| --- | --- |
| Contained in $U$ | A point of $A\setminus U$ |
| Disjoint from $U$ | A point of $U$ |

For example, take $E$ with blocks $\{a,b\},\{c\},\{d\},\{e\}$ and
form $F$ by merging just $\{c\}$ and $\{d\}$. For $U=\{a,c\}$,
$a,b$ stay on the boundary, $c$ enters by the first case, $d$ by the
second, and $e$ stays outside. Both boundaries are empty for $U=\varnothing$
or $U=A$, including the empty carrier.

## Proof

The module uses the bounded definitions from Base [#135](https://github.com/aabaa/mizar-evo-base/pull/135).
It imports only [relations](src/relations.miz) and [subset](src/subset.miz).
The following steps derive the needed parts internally.

* [EquivalenceOrder](https://github.com/aabaa/mizar-evo-base/blob/8bd76d91e64e588c4805fd6b73d7a3e127dd59f2/foundation/src/equivalence_order.miz#L41)
  compares equivalences on one carrier. Given inclusion, [keep the same
  upper witness](src/coarsened_equivalence_boundary.miz#L174) and
  [restrict the lower test](src/coarsened_equivalence_boundary.miz#L206)
  to obtain $H_E(U)\subseteq H_F(U)$ and $L_F(U)\subseteq L_E(U)$.
  Taking differences [preserves each old boundary point](src/coarsened_equivalence_boundary.miz#L235).
* [EquivalenceBoundary](https://github.com/aabaa/mizar-evo-base/blob/8bd76d91e64e588c4805fd6b73d7a3e127dd59f2/foundation/src/equivalence_boundary.miz#L53)
  tests a single equivalence and a subset of its carrier. For $F$,
  [excluding exterior witnesses](src/coarsened_equivalence_boundary.miz#L91)
  gives $L_F(U)=A\setminus H_F(A\setminus U)$ pointwise. Thus
  $D_F(U)=H_F(U)\cap H_F(A\setminus U)$. Both witnesses are neighbors
  of the same $x$.

For a point in $D_F(U)$, missing $D_E(U)$ means being in $L_E(U)$
or missing $H_E(U)$. Conversely, [reflexivity](src/coarsened_equivalence_boundary.miz#L265)
gives $L_E(U)\subseteq H_E(U)$. So the first row supplies both $F$ witnesses.
In the second row, missing $H_E(U)$ rules out $L_E(U)$ and hence $L_F(U)$.
The [resulting difference](src/coarsened_equivalence_boundary.miz#L310) is

$$
D_F(U)\setminus D_E(U)
=\bigl(L_E(U)\cap H_F(A\setminus U)\bigr)
\cup\bigl(H_F(U)\setminus H_E(U)\bigr).
$$

## Recovering the relation

The boundaries agree for **every** $U\subseteq A$ if and only if $E=F$.
Equality gives agreement by substitution. For the converse, suppose
$(x,a)\in F\setminus E$. The product bound gives $x,a\in A$ and
reflexivity forces $x\ne a$. Take

$$
V=H_E(\{a\})=\{u\in A:(u,a)\in E\}.
$$

This is the [singleton upper cut](src/coarsened_equivalence_boundary.miz#L316)
of EquivalenceOrder, using the unordered pair of $a$ with itself. It lies
in $A$, so the agreement hypothesis applies. By symmetry of $E$, every
$E$-neighbor of $a$ lies in $V$, giving [lower membership](src/coarsened_equivalence_boundary.miz#L381).
Yet $a$ [witnesses the inside](src/coarsened_equivalence_boundary.miz#L402)
and $x$ [witnesses the outside](src/coarsened_equivalence_boundary.miz#L421)
by symmetry of $F$. Thus $a\in D_F(V)\setminus D_E(V)$, a contradiction.
[Decomposing arbitrary members of $F$](src/coarsened_equivalence_boundary.miz#L494)
now gives $F\subseteq E$, and extensionality gives equality.

This original Base result compares boundary differences for arbitrary subsets.
It needs no global saturation of $U$, composition, quotient, or supplied family
of classes. Formal admission remains on hold.
