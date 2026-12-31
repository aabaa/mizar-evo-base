# Forward closure of a difference

[ClosedSubsetDifference](src/closed_subset_difference.miz) is an original
Base candidate. Let $R\subseteq A\times A$ be any relation and let
$U,V\subseteq A$ be forward closed. This means that every edge starting
in either set ends in that same set. Put $D=U\setminus V$ and $I=U\cap V$.
Then

$$
  D\text{ is forward closed}
  \quad\Longleftrightarrow\quad
  R\cap(D\times I)=\varnothing.
$$

Take an edge $xRy$ with $x\in D$. Since $x\in U$, closure of $U$
gives **$y\in U$**. The first conjunct records this fact. If $D$ is
closed, then $y\in D$, so $y\notin I$. Conversely, if no such edge
ends in $I$, then $y\notin V$ because $y$ already belongs to $U$.
Thus $y\in D$. Closure of $V$ is part of the statement and is unused
in the local criterion.

* If $U\subseteq V$, there is no source in $D$. Both conditions hold
  vacuously, including when $A$ is empty.
* If $U\cap V=\varnothing$, the forbidden target set is empty and
  $D=U$ is closed.
* For $A=U=\{a,b\}$, $a\ne b$, $V=\{b\}$ and $R=\{(a,b)\}$,
  both sets are closed. The edge from $a$ to $b$ violates both sides.

## Scope of the comparison

The source imports only the existing `relations` and `subset` modules.
It expresses difference by membership and uses `set_intersection(U,V)`
as the local witness. The pointwise argument uses six atoms
$x\in U,\ x\in V,\ y\in A,\ (x,y)\in R,\ y\in U,\ y\in V$.
No function, order, or previously proposed theorem is required.

One isolated locked, offline comparison passed on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`.
The six-atom bound comes from the fixed kernel. The result is local
comparison evidence only. Formal #474 remains on HOLD.
