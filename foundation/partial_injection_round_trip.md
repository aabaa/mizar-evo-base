# B55 · Partial injections and their inverses

[PartialInjectionRoundTrip](src/partial_injection_round_trip.miz#L130-L182)
is an original Base draft. The single isolated comparison passed.
Independent audit is pending.

Let $R\subseteq A\times B$ and $S\subseteq B\times C$ have at most one
edge in each row and in each column. Write $\Delta_D=\{(x,x)\mid x\in D\}$.
The [seven witnesses](src/partial_injection_round_trip.miz#L1528-L1534)
are as follows.

| Set | Construction and conclusion |
| --- | --- |
| $I,J$ | $R^{-1}, S^{-1}$, both partial injections |
| $P$ | $I\circ R=\Delta_{\operatorname{dom}R}$ |
| $Q$ | $R\circ I=\Delta_{\operatorname{ran}R}$ |
| $H$ | $S\circ R$, a partial injection |
| $K$ | $I\circ J=H^{-1}$, a partial injection |
| $M$ | $\operatorname{ran}R\cap\operatorname{dom}S=\operatorname{ran}J\cap\operatorname{dom}I$ |

The statement uses the range of a converse for the original domain and
proves its membership law. Each graph has a product bound, so testing
all ordered pairs determines the whole set. The first four witnesses do
not depend on $S$. One can take $C=B$ and $S=\varnothing$ for the
single-graph result.

## Exact middle restriction

Both factorizations hold with the **same** middle set.

$$
\begin{aligned}
H &= (S\cap(M\times C))\circ(R\cap(A\times M)),\\
K &= (I\cap(M\times A))\circ(J\cap(C\times M)).
\end{aligned}
$$

For example, suppose $R=\{(a,b),(d,e)\}$ and $S=\{(b,c),(f,g)\}$
with distinct labels. The only usable middle point is $b$. The forward
graph is $\{(a,c)\}$ and the reverse graph is $\{(c,a)\}$. If the two
middle supports are disjoint, both graphs are empty.

## Proof guide

1. [Separate the converse](src/partial_injection_round_trip.miz#L249-L497)
   in the transposed rectangle. Every original edge has its two endpoints
   in bounds. Exchanging coordinates swaps the row and column uniqueness
   tests. The same witness gives an occupied row of $R$ and an incoming
   edge of $I$.
2. [Build a product](src/partial_injection_round_trip.miz#L499-L761)
   by retaining precisely the endpoint pairs with a two-edge path.
   Two paths from the same source have the same middle point by the
   first graph's functionality, then the same end by the second's.
3. [Identify each square](src/partial_injection_round_trip.miz#L763-L897).
   A path $x\mathrel R y\mathrel I z$ also gives $y\mathrel I x$.
   Functionality of $I$ forces $x=z$. Conversely, any incoming edge
   of $I$ at $x$ supplies the two steps from $x$ back to itself.
   Exchange $R$ and $I$ for the range identity.
4. [Reverse a path](src/partial_injection_round_trip.miz#L899-L1048)
   through the very same middle point. This proves the edge equivalence
   between $H$ and $K$ in both directions. Each product is single-valued,
   so the equivalence gives column uniqueness for both.
5. [Restrict both products](src/partial_injection_round_trip.miz#L1050-L1344).
   A middle point lies in $M$ exactly when it has an incoming first edge
   and an outgoing second edge. Every path survives both intersections,
   and forgetting the restrictions recovers an original path.

A mathematical consequence is that $M$ is the least sufficient middle
set. Omitting $b\in M$ loses a path $a\mathrel R b\mathrel S c$, and
functionality of $R$ excludes any replacement middle for $(a,c)$.
The reverse argument uses functionality of $J$. The formal statement
gives membership and the two restricted products. It does not separately
quantify over alternative middle sets.

## Comparison scope

Only the public [relations](src/relations.miz) and [subset](src/subset.miz)
modules are imported. The private definitions for graphs, paths and
composition are identical to B50's. The two reverse filter definitions
are identical to Base `7ac2f1e`. They are local because the current public
modules do not export them. No earlier proof was moved or imported.

The prior screen covered 294 saved attempts in 51 series, historical
Foundation sources and additional drafts. No equivalent target was found.
B27 STOP tests full diagonal inclusions for arbitrary relations. B53 STOP
compares parallel partial composites including empty rows. The old MML
inverse-function route and earlier STOPs remain closed.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement | `3e29cfc3e7947b11059b69ff767da7f1bb56990aa83701e1a733191672685484` |
| Module | `2604f3a82de1bdbb92ae1a2c16a54ccbfad4f7f0df72a83e119fa869df5cd7ce` |

Locked/offline metadata and verification each exited 0 with empty stderr
and separate fresh directories. Metadata listed only dependency-free Base
0.1.0. Verification returned aggregate `success:true` with the fixed
six-atom limit. All seven input hashes were unchanged. No replay, pin,
Kernel, TCB, import authority or admission changes. No MML coverage claim.

Supplementary enumeration for carriers of sizes 0 through 4 checked
113,381 pairs of partial injections and 1,661,271 choices of a middle
subset. Both restricted products were preserved exactly when the subset
contained $M$. Dropping column uniqueness allows an off-diagonal edge in
$P$. Dropping row uniqueness allows one in $Q$. These checks carry no
proof credit.
