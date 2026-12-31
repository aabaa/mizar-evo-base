# B67 · Graph containment by restriction

[RestrictionContainment](src/restriction_containment.miz#L110-L139)
is an original Base draft. Its sole isolated comparison passed.

Let $R,S\subseteq A\times B$. Write $D=\operatorname{dom}R$ and
$E=\operatorname{ran}R$. Each test uses a condition on **the larger
candidate $S$**. Neither test requires totality or a uniqueness
assumption on $R$.

| Hypothesis on $S$ | Exact test |
| --- | --- |
| Each input has at most one output | $R\subseteq S\iff R=S\cap(D\times B)$ |
| Each output has at most one input | $R\subseteq S\iff R=S\cap(A\times E)$ |

For a partial injection $S$ both tests apply. Every subgraph of $S$
is itself a partial injection.

For arbitrary $T,U\subseteq B\times C$ the same theorem constructs
$H=T\circ R$ and $K=U\circ S$ inside $A\times C$ and proves

$$
R\subseteq S\ \land\ T\subseteq U\quad\Longrightarrow\quad H\subseteq K.
$$

This implication requires neither uniqueness condition. It makes no
claim of reflection.

## Proof

[The domain and product bounds](src/restriction_containment.miz#L141-L203)
allow us to separate the occupied rows from $A$. Every member of a
graph in the theorem is a pair, so [checking pairs suffices](src/restriction_containment.miz#L205-L366)
for inclusion and equality. Either proposed equality immediately
gives $R\subseteq S$ by intersection.

* [Domain restriction](src/restriction_containment.miz#L369-L489).
  Assume $R\subseteq S$. Every edge of $R$ survives the cut. If
  $(x,y)\in S$ and $x\in D$, choose $z$ with $(x,z)\in R$. Both
  edges lie in $S$, so row uniqueness gives $y=z$.
* [Range restriction](src/restriction_containment.miz#L492-L600).
  Again every edge of $R$ survives. If $(x,y)\in S$ and $y\in E$,
  choose $z$ with $(z,y)\in R$. Column uniqueness gives $x=z$.
* [Partial injections](src/restriction_containment.miz#L602-L675).
  Any two edges of $R$ sharing an input or output are also two
  such edges in $S$. The corresponding uniqueness law applies.
* [Composition](src/restriction_containment.miz#L678-L902).
  Separate endpoint pairs joined by two edges. A witness $y$ for
  $(x,z)\in H$ gives $(x,y)\in R$ and $(y,z)\in T$. The two
  inclusions put those same edges in $S$ and $U$, so the same $y$
  witnesses $(x,z)\in K$.

## Why the guards matter

Take $R=\{(0,a)\}$. Adding $(0,b)$ with $b\ne a$ to form $S$
leaves both edges in the domain cut. Adding $(1,a)$ instead leaves
both in the range cut. These examples isolate the two uniqueness
conditions. Empty graphs and missing rows require no extra witnesses.

## Comparison record

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Existing native executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement | `f3c004a0b2644b03f2b452e052b8a462b42c850e6eb3712e58476e6eb3aa0305` |
| Module | `5f1f8284884aa169271ebe3f64d9a80740d1c4971fc0449d312bbd6c8c36714f` |

The screen covered 306 saved Base comparisons, including 172 nonzero
exits. No matching theorem or equivalent STOP was identified. B53,
B56 and B58 remain closed. No separate B63 or B64 records were found.
B59 concerns images of subsets under a single injection. B61 maximizes
domains of inverse restrictions. B65 compares recoverable intersections
as the restoration grows. The local domain and path constructions
follow B50. Only the parent relations and subset modules are imported.

Comparison 001 is closed. Locked, offline metadata and verification
exited zero with empty stderr and all seven inputs unchanged. The
fixed six-atom limit was retained. The verifier reports aggregate
success without a per-step trace. Supplemental finite checks covered
270,763 pairs and 8,459 nested-factor composition cases. Combinatorial
counts agreed.

Local comparison only. Independent review remains pending. No new
axioms, pin change, ordinary admission or coverage credit.
