# The boundary of a subset under an equivalence

Let $E$ be an equivalence on $A$ and let $U\subseteq A$. For $x\in A$,
write $[x]=\{y\in A:xEy\}$. The upper saturation $H(U)$ consists of
points whose class meets $U$. The lower saturation $L(U)$ consists of
points whose class lies in $U$. Write $D(U)=H(U)\setminus L(U)$.

[EquivalenceBoundary](src/equivalence_boundary.miz#L53) identifies every
point of the boundary, even when only some classes meet both sides.

$$
x\in D(U)\iff x\in A
\land (\exists u\in U\; xEu)
\land (\exists v\in A\setminus U\; xEv).
$$

The [two witnesses](src/equivalence_boundary.miz#L47) must belong to the
same class as $x$. For example, with classes $\{a,b\}$, $\{c\}$ and
$\{d\}$ and $U=\{a,c\}$, the boundary is $\{a,b\}$. The singleton
classes contribute no points, even though one lies on each side.

## Proof

For $x\in A$, every neighbor belongs to $U$ exactly when no neighbor
belongs to $A\setminus U$. Outside $A$ both membership tests are false
after the carrier restriction. Thus [by extensionality](src/equivalence_boundary.miz#L129)

$$
L(U)=A\setminus H(A\setminus U).
$$

Since $H(U)\subseteq A$, [taking the difference](src/equivalence_boundary.miz#L134)
gives $D(U)=H(U)\cap H(A\setminus U)$. Expanding the two upper
memberships gives the pointwise test.

A subset is $E$-closed if every neighbor in $A$ of a member is also a
member. The proof writes emptiness as inclusion in the empty set.

* [If the boundary is empty](src/equivalence_boundary.miz#L163), every
  $x\in U$ witnesses $x\in H(U)$ by reflexivity. It must then belong to
  $L(U)$, so every neighbor belongs to $U$.
* [If the subset is closed](src/equivalence_boundary.miz#L212), choose
  $u\in U$ with $xEu$ for any $x\in H(U)$. For each $v\in A$ with
  $xEv$, symmetry and transitivity give $uEv$. Closure puts $v$ in $U$.
  Hence $x\in L(U)$ and the boundary is empty.

The [last clause](src/equivalence_boundary.miz#L287) explicitly excludes
boundary points in all three cases below. The saturation values follow
from the definitions and reflexivity.

| Case | $H(U)$ | $L(U)$ | $D(U)$ |
| --- | --- | --- | --- |
| $U=\varnothing$ | $\varnothing$ | $\varnothing$ | $\varnothing$ |
| $U=A$ | $A$ | $A$ | $\varnothing$ |
| $A=\varnothing$ (forces $U=\varnothing$) | $\varnothing$ | $\varnothing$ | $\varnothing$ |

## Scope and comparison

This original Base proof uses the bounded cuts of B107 and
`RelativeComplement` locally. It imports only [relations](src/relations.miz)
and [subset](src/subset.miz). The complement identity specializes
`BoundedPreimageDuality`. B107's extremal properties already imply the
global emptiness criterion. The pointwise description of all mixed
classes for a supplied equivalence is the distinct result. It requires
no function, quotient or chosen representative.

One isolated `mizar verify --locked --offline --message-format json`
comparison passed on Base `966bd357269e7e20ad62211fa444f634ef034749`
with processor `b909a5faba5cb31877c17e0d6f6359db3972eb55` and the
unchanged six-atom limit. All seven input digests were unchanged.
This is local comparison evidence. Formal admission remains on hold.
