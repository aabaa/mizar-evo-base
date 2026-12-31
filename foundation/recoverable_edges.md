# B65 · Recoverable edges of a partial map

[RecoverableEdges](src/recoverable_edges.miz#L80-L113) is an original
Base candidate. Its first isolated comparison passed. Independent review
is pending.

For partial maps $R:A\rightharpoonup B$ and $S:B\rightharpoonup A$,
write $S^\smile$ for the converse graph. Then

$$
H_S=R\cap S^\smile,\qquad
(x,y)\in H_S \iff (x,y)\in R\ \land\ (y,x)\in S.
$$

**This is the greatest partial injection contained in both graphs.**
In fact every set $P$ contained in both $R$ and $S^\smile$ is contained
in $H_S$. The restoration is supplied. Changing it can select a different
source for the same output.

For any other partial map $T:B\rightharpoonup A$,

$$
S\subseteq T \implies H_S\subseteq H_T,\qquad
H_{S\cap T}=H_S\cap H_T.
$$

The second equality holds even for incomparable restorations.

## Example

Let $A=\{0,1,2,3\}$, $B=\{a,b,c\}$ and
$R=\{(0,a),(1,a),(2,b)\}$. A dash means the row is absent.

| Restoration | at $a$ | at $b$ | at $c$ | Recoverable edges |
| --- | --- | --- | --- | --- |
| $S$ | 0 | – | 3 | $(0,a)$ |
| $T$ | 0 | 2 | 3 | $(0,a),(2,b)$ |
| $U$ | 1 | 2 | – | $(1,a),(2,b)$ |
| $T\cap U$ | – | 2 | – | $(2,b)$ |

The collision at $a$ is resolved by the return value. Extending $S$
to $T$ recovers the edge at 2. The return from $c$ to 3 creates no
edge because 3 has no forward value. If either graph is empty, the
recoverable graph is empty.

## Construction and proof

1. [Construct the converse](src/recoverable_edges.miz#L116-L196).
   Separate $I=S^\smile$ from $A\times B$. The bound on $S$ ensures
   every reversed pair fits. Intersecting with $R$ gives the exact
   two-edge test on all endpoints.
2. [Prove the greatest-subgraph claim and injectivity](src/recoverable_edges.miz#L198-L335).
   Membership in both graphs implies membership in the intersection.
   The product bound and single-valuedness follow from $R$. Two edges
   ending at $y$ give two values of $S$ at $y$, so their sources coincide.
3. [Compare restorations](src/recoverable_edges.miz#L337-L525).
   Write $J=T^\smile$. Decomposing each member of $I$ as a pair
   turns $S\subseteq T$ into $I\subseteq J$. For the meet, $I\cap J$
   lies in the same rectangle and reverses exactly $S\cap T$.
   Both sides of $(R\cap I)\cap(R\cap J)=R\cap(I\cap J)$
   have the same arbitrary members.
4. [Choose the witnesses](src/recoverable_edges.miz#L526-L657).
   The first two sets $I,H$ are fixed before quantifying over $T$.
   The inner witnesses are $J$ and $K=R\cap J$. Only monotonicity
   uses the inclusion hypothesis.

## Scope and evidence

The duplicate screen covered 305 saved comparisons including 172 nonzero
exits. No equivalent theorem or matching STOP was identified. B61 also
tests returning edges while maximizing domains. Here the maximum orders
subgraphs by inclusion. There is no domain construction, comparison of
composites (B53), inverse uniqueness (B56) or closure extension (B58).
The proof follows elementary bounded converse and subset arguments
from B60 and B37 locally. Only the parent relations and subset modules
are imported.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Fixed executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement | `1a75b13ca0f6807930a78a3e0c7f9ca7597137e3204c9d884a54720202cfd144` |
| Module | `8828ad2c1e34c6c22d90052879d3b72dc2b6cb21a5d1aadf004459772a292921` |

Comparison 001 is closed. Locked, offline metadata and verification
each exited 0 with empty stderr and seven unchanged input files. The
six-atom bound was unchanged. The verifier reports aggregate success
without a per-step trace.

Supplemental checks covered 10,280 partial-map pairs, 51,448 subgraphs
and 563,864 triples on carriers of sizes zero through three in two
layouts. Independent counts agreed. These checks carry no proof credit.

Local draft only. No prior rerun, new axiom, pin change, ordinary
admission or coverage claim.
