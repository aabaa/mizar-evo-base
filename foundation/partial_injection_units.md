# B66 · Idempotence and local identities for partial injections

[PartialInjectionUnits](src/partial_injection_units.miz#L96-L132)
is one original Base draft. Let $P\subseteq A\times A$ have at most
one edge in each row and each column. Write $\Delta_U$ for the
identity on $U$. Then

$$
P\subseteq P^2 \iff P^2=P \iff P\subseteq\Delta_A.
$$

Under these conditions $D=\operatorname{dom}P=\operatorname{ran}P$
and $P=\Delta_D$. No row outside $D$ is added. The empty graph
satisfies all three tests. The reverse inclusion alone would fail
as a criterion since a single edge from 0 to 1 has empty square.

## Two local identity tests

The same theorem lets $P$ move points outside the part used by $R$.
Neither test assumes idempotence. Composition $R\circ P$ takes the
$P$ step first.

For $R\subseteq A\times B$ with at most one source per output,

$$
R\subseteq R\circ P \iff R=R\circ P
\iff \Delta_{\operatorname{dom}R}\subseteq P.
$$

For $R\subseteq B\times A$ with at most one value per input,

$$
R\subseteq P\circ R \iff R=P\circ R
\iff \Delta_{\operatorname{ran}R}\subseteq P.
$$

For example, $P=\{(0,0),(1,2)\}$ acts as a right identity on
$R=\{(0,a)\}$ even though $P^2\ne P$. The uniqueness hypothesis
on $R$ matters. If $R=\{(0,a),(1,a)\}$ and $P$ swaps 0 and 1,
then $R\circ P=R$ without either domain loop. Reversing the edges
of $R$ gives the corresponding example for the left identity.

## Proof

1. [Right identity](src/partial_injection_units.miz#L157-L279).
   Factor each edge $(x,z)$ of $R$ as $(x,y)$ in $P$ followed by
   $(y,z)$ in $R$. Source uniqueness in $R$ forces $x=y$, giving
   the loop at $x$. Conversely these loops factor every edge.
   For any such path, the loop at $y$ and source uniqueness in $P$
   force $x=y$, so composition adds no edges.
2. [Left identity](src/partial_injection_units.miz#L283-L405).
   In the opposite order the two $R$ edges share an input.
   Single-valuedness gives $y=z$. The loop at $y$ similarly
   collapses every path by single-valuedness of $P$.
3. [Specialize to $R=P$](src/partial_injection_units.miz#L582-L643).
   The right identity test gives the domain loops. By
   [row uniqueness](src/partial_injection_units.miz#L409-L465)
   every edge is its row's loop. Conversely a diagonal graph
   contains those loops. [Each loop witnesses both supports](src/partial_injection_units.miz#L469-L580),
   giving the exact partial identity. All products are expressed
   by two-edge paths on arbitrary endpoints. Product bounds ensure
   every graph member is a pair.

## Distinctness and comparison

B62 identifies the largest diagonal subgraph of a partial map and
characterizes idempotence on the image. Its hypotheses allow the
idempotent $\{(0,1),(1,1)\}$. B66 rules out the extra edge by
injectivity and derives equality from one-sided inclusion. B21 starts
with a prescribed partial identity. Here the loops are forced in a
candidate that can move other points. B65 concerns recoverable edges
and B67 concerns graph containment by restriction. The screen covered
307 saved comparisons, including 172 nonzero exits. No equivalent
target or matching stop was identified. Only the parent relations
and subset modules are imported.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Existing executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement | `480cc716e65d2247c69717f2a789dd8c7340b25fff16aca245cba35d76634386` |
| Module | `1bfa19f46f08bd2b198fb131e825169d1b0b5780cfd6cc51dd97af31de091c16` |

Comparison 001 passed and is closed. Locked, offline metadata and
verification both exited zero with empty stderr and seven unchanged
inputs. The six-atom bound was unchanged. The verifier reports
aggregate success without a per-step trace. Supplemental checks on
carriers of sizes zero through four covered 253 partial injections
and 175,737 cases in each composition order.

Local draft for independent review. No prior replay, pin change,
ordinary admission or coverage credit.
