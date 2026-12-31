# B61 · Largest domains of mutually inverse restrictions

[MaximalMutualInverseRestriction](src/maximal_mutual_inverse_restriction.miz#L106-L143)
is an original Base draft for [Formal #39, B61](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8243163741).
Its single isolated comparison passed. Independent review is pending.

Let $R\subseteq A\times B$ and $S\subseteq B\times A$ be single-valued.
The source calls these graphs $F$ and $G$. Write $SR=S\circ R$, so a path
in $SR$ traverses $R$ first. Separate the two fixed sets

$$
I=\{x\in A\mid \exists y\ ((x,y)\in R\land(y,x)\in S)\},\qquad
J=\{y\in B\mid \exists x\ ((y,x)\in S\land(x,y)\in R)\}.
$$

Then $R|_I:I\to J$ and $S|_J:J\to I$ are mutual inverses.
**The pair $(I,J)$ is greatest under componentwise inclusion.**
Whenever the two maps restrict to inverse bijections between $U\subseteq A$
and $V\subseteq B$, both $U\subseteq I$ and $V\subseteq J$ hold.

## Undefined rows

Take $A=\{0,1,2,3\}$, $B=\{a,b,c\}$,
$R=\{(0,a),(1,a),(2,b)\}$ and $S=\{(a,0),(c,3)\}$.
Only $0$ and $a$ return to themselves. The row at $1$ returns to $0$,
the path from $2$ stops at $b$, and $3$ has no first edge. The path
from $c$ stops at $3$. Hence $(I,J)=(\{0\},\{a\})$.

[Base #114, B35](https://github.com/aabaa/mizar-evo-base/pull/114)
assumes both maps are total. A total extension can change the answer.
Adding $R(3)=c$ and $S(b)=2$ would create two new returning pairs.
B61 uses only existing edges. An empty map on either side gives two
empty fixed sets, including when a carrier is empty.

## Proof

1. [Construct the four witnesses](src/maximal_mutual_inverse_restriction.miz#L776-L866).
   Bounded separation gives $I,J$. Take $X=R\cap(I\times J)$ and
   $Y=S\cap(J\times I)$.
2. [Identify each retained row](src/maximal_mutual_inverse_restriction.miz#L333-L559).
   Given $(x,y)\in R$ with $x\in I$, the first edge in a return path
   from $x$ must end at $y$ by single-valuedness. Hence $(y,x)\in S$,
   and the same edges in reverse order put $y$ in $J$. Conversely
   these two edges witness both fixed points. Thus
   $(x,y)\in X$ iff $x\in I$ and $(x,y)\in R$, equivalently iff
   $(x,y)\in R$ and $(y,x)\in S$. Every $x\in I$ has such a value
   by its own path witness. Uniqueness is inherited. Exchange the
   graphs to obtain the same conclusions for $Y$.
3. [Prove the identities](src/maximal_mutual_inverse_restriction.miz#L561-L615).
   Each retained edge has its reverse. Every input therefore returns,
   and single-valuedness of the second graph forces every path back
   to its start. Thus $YX=\Delta_I$ and $XY=\Delta_J$ on all endpoints.
4. [Bound all competitors](src/maximal_mutual_inverse_restriction.miz#L617-L774).
   More generally, take any $P\subseteq R$ and $Q\subseteq S$ with
   $QP=\Delta_U$ and $PQ=\Delta_V$. For $x\in U$ the diagonal gives
   a witness $y$ with $x\mathrel P y\mathrel Q x$. The same witness
   works in $R,S$, so $x\in I$. Swapping sides gives $V\subseteq J$.
   This proves a bound on the specified diagonal supports. Extra edges
   of arbitrary subgraphs can be invisible to both composites. For actual
   inverse restrictions the supports are exactly their domains.

## Scope and evidence

The screen covered 302 saved comparisons, including 172 nonzero exits.
B31 concerns a three-map chain, B42 square-fixed parts, B55 partial
injections and B56 inverse uniqueness. No equivalent STOP was identified.
The proof adapts the local graph arguments of B35, including the B30 path
and B17 unit arguments. It imports only the parent relations and subset
modules. No stopped result or B59/B51/B52 definition is used.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Fixed comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement | `d6f5202179f76b29bfa31584f249c1ac020b2013c3a2636d956bfd6a4e17be1b` |
| Module | `8850b20fddc3b5f3df1a1835dae75e07cf4a565a1e15d6434209ff7d68b3eb64` |

Run 001 used the unchanged six-atom bound. Locked/offline metadata and
verification each exited 0 with empty stderr. The seven input hashes
were unchanged. The verifier reports aggregate success.

Supplemental enumeration covered 10,280 partial-map pairs on carriers of
sizes zero through three in two layouts, with the second carrier starting
at 0 or 4. Of 262,016 subgraph pairs, 143,026 satisfied the two diagonal
equations and 16,554 were inverse restrictions. A separate count by
disjoint mutual edges confirmed these totals. These checks carry no
proof credit.

Draft only. No ordinary admission, coverage, pin, Kernel or TCB change.
