# B85 · The greatest solution of a relational inclusion

This original Base draft uses left-to-right composition. Write $aRb$ for
$(a,b)\in R$. Fix $R\subseteq A\times B$ and $T\subseteq A\times C$.
A relation $X\subseteq B\times C$ is admissible if $R;X\subseteq T$.
The predicate [composite_below](src/relational_residual.miz#L22) expresses
this by requiring $aTc$ for every path $aRb$, $bXc$.

## Given a residual

[RelationalResidualGreatest](src/relational_residual.miz#L37) takes a
supplied $Q\subseteq B\times C$ with the law

$$
bQc \iff b\in B\ \land\ c\in C\ \land\ \forall a\,(aRb\Rightarrow aTc).
$$

For every $X\subseteq B\times C$ it proves

$$
R;X\subseteq T \iff X\subseteq Q.
$$

[Admissibility](src/relational_residual.miz#L65) follows from the law
itself. If $aRb$ and $bQc$, apply the column inclusion at $a$ to get
$aTc$. Thus any $X\subseteq Q$ is admissible too.

[Conversely](src/relational_residual.miz#L93), suppose $X$ is admissible.
Every member of $X$ is a pair $(b,c)$ in the product. For each $a$ with
$aRb$, the edge $bXc$ gives a path to $c$, hence $aTc$. The column
law now puts $(b,c)$ in $Q$.

So $Q$ is greatest. In particular [no admissible extension](src/relational_residual.miz#L193)
can enlarge it. If $X$ is [any maximal admissible relation](src/relational_residual.miz#L210),
then $X\subseteq Q$. Since $Q$ is an admissible extension of $X$,
maximality gives $Q\subseteq X$. Extensionality gives $X=Q$. This also
shows that two bounded relations satisfying the column law coincide.

For [an empty column](src/relational_residual.miz#L255), take
$b\in B\setminus\operatorname{ran}(R)$. An incoming edge would witness
$b\in\operatorname{ran}(R)$, so the implication holds for every $c\in C$.
Thus $\{b\}\times C\subseteq Q$.
In particular $R=\varnothing$ gives $Q=B\times C$.

The bound on $X$ matters. For $R=T=\varnothing$ and $B=C=\{0\}$,
the relation $X=\{(1,0)\}$ satisfies $R;X\subseteq T$ but lies outside
$Q=\{(0,0)\}$.

## Constructing a residual

[RelationalResidualExists](src/relational_residual.miz#L296) starts
with $R,T$ alone. The [bounded definition](src/relational_residual.miz#L291)
filters $B\times C$, keeping $p$ when $p=(b,c)$ for some $b,c$ whose
columns satisfy the inclusion. The bound excludes nonpairs. Injectivity
of the ordered pair identifies both coordinates, so the filter satisfies
exactly the supplied law. This argument needs no family of columns and
works for empty carriers. The conditional theorem precedes this constructor
and uses only the supplied hypotheses.

## Comparison record

The module imports only the parent’s public `relations` and `subset`.
The screen covered 320 saved comparisons in 77 series, including earlier
STOPs. #125 B74 compares rows of one relation. #126 B75 compares rows
before and after composition. The universal preimage adjunction treats
subsets of carriers. Here both the competing $X$ and the greatest $Q$
are relations. No duplicate was found.

Separate finite checks enumerated every relation for carrier sizes
from zero through three with total size at most seven. All 314,608
triples $(R,T,X)$ passed across 17,915 pairs $(R,T)$, with 106,605
admissible triples and 5,533 empty columns counted across the pairs.

| Record | Value |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statements SHA-256 | `5495eb58049698ba8e808ea91694e8c7da92cdb41ab4d51b502a43f31497ce8d` |
| Module SHA-256 | `55a0fb7789164aab6e0cb2033d9fb96742a4353349c98020f8bc9b3ad3556e31` |

Comparison 001 was the sole scoped run. Locked, offline metadata and
verification both exited 0 with empty stderr. Verification returned
`success=true`. All seven input hashes matched across four snapshots.
The saved processor record and Kernel guard document the unchanged
six-atom limit. No per-step atom trace is available.

Local draft pending independent review. No replay, formal Gate execution,
Kernel change, pin change or admission.
