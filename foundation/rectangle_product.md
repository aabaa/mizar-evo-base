# B82 · Rectangularity of a coordinatewise relation product

[RectangleProduct](src/rectangle_product.miz#L41) is an original Base draft.
Write $xRy$ for $(x,y)\in R$. A relation is rectangular when $xRy$,
$zRy$ and $zRw$ imply $xRw$. The coordinates may repeat.

For $R\subseteq A\times B$ and $S\subseteq C\times D$, the product
specification requires both

$$
P\subseteq (A\times C)\times(B\times D)
\qquad\text{and}\qquad
(x,u)\,P\,(y,v)\iff xRy\land uSv
$$

for all objects $x,y,u,v$. The bound rules out extra edges whose
endpoints cannot be decomposed. Pairing the two sources and the two
targets is essential.

## Two conclusions

**[Existence](src/rectangle_product.miz#L59).** The proof supplies
`relation_product(A,B,C,D,R,S)`. Separation keeps precisely the elements
of the bounding product of the form $((x,u),(y,v))$ with $xRy$ and
$uSv$. Applying ordered-pair injectivity twice recovers all four
coordinates. The two factor bounds ensure every such edge survives.

**[Any supplied product](src/rectangle_product.miz#L119).** The second
conjunct assumes only the stated specification of $P$ and proves three
implications independently of the construction.

| Hypotheses | Conclusion |
| --- | --- |
| $R$ and $S$ rectangular | $P$ rectangular |
| $P$ rectangular and one edge $uSv$ | $R$ rectangular |
| $P$ rectangular and one edge $xRy$ | $S$ rectangular |

For [preservation](src/rectangle_product.miz#L137), the first and last
of three product edges put all four endpoints in the paired carriers.
Decompose them as $(x,u),(y,v),(z,s),(w,t)$. Projecting the three edges
gives $xRy,zRy,zRw$ and $uSv,sSv,sSt$. The factors supply $xRw$ and
$uSt$, giving $(x,u)\,P\,(w,t)$.

For [reflection to R](src/rectangle_product.miz#L271), fix a single
$uSv$. Then $(x,u)\,P\,(y,v)$ is equivalent to $xRy$. Lift the three
edges along this same fixed edge, complete in $P$ and project back.
[Reflection to S](src/rectangle_product.miz#L332) fixes $xRy$ instead.
Neither direction requires rectangularity of the factor supplying the edge.

## Empty factors

With an edge in each factor, the three implications give rectangularity
of $P$ iff both factors are rectangular. An empty factor forces the product
to be empty, hence rectangular. Its edge guard is vacuous.

For example, $T=\{(0,0),(1,0),(1,1)\}$ lacks $(0,1)$. Both products of
$T$ with the empty relation, in either order, are empty. Neither yields
rectangularity of $T$. This example and the finite checks are separate
from the formal statement.

## Scope and evidence

Only `relations` and `subset` are imported. All new definitions are
public. The initial screen covered 321 saved comparisons in 78 series.
B76 concerns rows, converse and overlap, B79 the converse triple product,
B80 row and column cuts, and B81 intersection and separated union.
B26 STOP concerns coordinate isomorphisms. The concurrent B86 and B87
records concern residuals. No duplicate was found. Prior STOPs stay closed.

Direct finite checks covered 474,721 ordered pairs of relations with the
four carrier sizes independently ranging from zero through three. All
58,081 preservation cases and 61,393 guarded cases in each reflection
direction passed. Removing the guard failed 7,168 times in each direction.

Comparison 001 was the only comparison. Locked, offline metadata and
verification both exited 0 with empty stderr. Verification returned
`success=true`. All seven input hashes matched across four snapshots.

| Record | Value |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement SHA-256 | `9f26cb7ae637e4581558f5743ef386b6a948340e368efc3221412bef63227502` |
| Module SHA-256 | `9f33faaa58d3a6f199d59903aa82c01c6c0e732fac7f6c87521f2aa56eae64b9` |

The saved processor record and source guard document the six-atom limit.
No independent build attestation or runtime atom trace is available.
Local draft pending independent review. No replay, formal Gate, Kernel
or pin change, or admission.
