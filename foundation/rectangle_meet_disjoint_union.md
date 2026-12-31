# B81 · Intersection and separated union of rectangular relations

[RectangleMeetDisjointUnion](src/rectangle_meet_disjoint_union.miz#L35)
is an original Base draft. Write $xTy$ for $(x,y)\in T$. Rectangularity
means that $xTy$, $zTy$ and $zTw$ imply $xTw$.

Let $R,S\subseteq A\times B$ both be rectangular.

1. $R\cap S$ is rectangular.
2. If $\operatorname{dom}R\cap\operatorname{dom}S=\varnothing$ and
   $\operatorname{ran}R\cap\operatorname{ran}S=\varnothing$, then
   $R\cup S$ is rectangular.

The domain test concerns occupied rows and the range test concerns
occupied columns. The carriers may coincide. The statement expresses
union membership directly as $xRy\lor xSy$. Empty relations and repeated
coordinates are allowed.

## Proof

[Intersection](src/rectangle_meet_disjoint_union.miz#L82).
The three edges belong to both relations. Complete the corner once in
$R$ and once in $S$. The resulting edge belongs to the intersection.

[Separated union](src/rectangle_meet_disjoint_union.miz#L125).
Suppose the union contains $(x,y),(z,y),(z,w)$. Choose the relation
containing the middle edge $(z,y)$. The first edge shares its column
$y$, so disjoint ranges force it into the same relation. The last edge
shares its row $z$, so disjoint domains force it there too. Rectangularity
in that relation supplies $(x,w)$ in the union.

## Three-edge counterexample and its transpose

Take $A=B=\{0,1\}$. Each operand below is rectangular, being a singleton,
a row or a column. Each union has exactly three edges.

| Separation retained | $R$ | $S$ | Shared coordinate | Missing corner |
| --- | --- | --- | --- | --- |
| Domains only | $\{(0,0)\}$ | $\{(1,0),(1,1)\}$ | Column $0$ | $(0,1)$ |
| Ranges only | $\{(0,0)\}$ | $\{(0,1),(1,1)\}$ | Row $0$ | $(1,0)$ |

The first union fails the rule at $(x,y,z,w)=(0,0,1,1)$. Transposing
both operands gives the second failure at $(1,1,0,0)$. Thus neither
separation alone guarantees closure. These examples are separate finite
checks. The theorem makes no general union claim.

## Scope and evidence

The proof imports only `relations` and `subset`. It uses the public
intersection and range definitions, four predicates defined here and
local deductions. A saved-record screen covered 319 comparisons in
76 series. B76 concerns row equivalence, converse and overlap, B79 the
converse triple product, and B80 restriction and recovery. B22 STOP
concerns pasting total maps on disjoint domains. No matching obligation
was found. All prior STOPs remain closed.

For carrier sizes zero through four, a separate enumeration found 3,499
rectangular relations among 74,963 relations. It checked all 4,882,269
ordered pairs of rectangular operands on common carriers for intersection
and all 15,761 doubly separated pairs for union. All passed.

Comparison 001 was the sole scoped comparison. Locked, offline metadata
and verification both exited 0 with empty stderr. Verification returned
`success=true`. All seven input hashes matched across four snapshots.

| Record | Value |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement SHA-256 | `3dbf6da874babf7ecec2ce058483138ff1c2c7c4bd73f3e159c4149f7fbd3255` |
| Module SHA-256 | `3b94dbe01b8154c292130284f9253b5296ecbe8607eaf9aa93c1620e3ed789c2` |

The fixed processor record and source guard document the six-atom limit.
There is no per-step runtime trace. Local draft pending independent review.
No replay, Kernel or pin change, formal Gate execution or admission.
