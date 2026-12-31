# B84 · Rectangularity after a partial injection

[RectanglePartialInjection](src/rectangle_partial_injection.miz#L43) is an
original Base draft. Let $R\subseteq A\times B$ and let $S\subseteq B\times C$
be a partial injection. Each input has at most one output and each output
has at most one source. Write $T=R;S$, so $xTc$ means that some $b\in B$
satisfies $xRb$ and $bSc$.

A relation is rectangular when $xRb$, $zRb$ and $zRd$ imply $xRd$.
The theorem proves both implications.

* If $R$ is rectangular, then $T$ is rectangular.
* If $T$ is rectangular and $\operatorname{ran}R\subseteq\operatorname{dom}S$,
  then $R$ is rectangular.

The [coverage predicate](src/rectangle_partial_injection.miz#L38) asks for
an output in $C$ at each element of `graph_range(R)`. The bound on $S$
makes this exactly the stated inclusion. Unused elements of $B$ may have
empty rows. The [composite](src/rectangle_partial_injection.miz#L23) is
specified by its edges, with no separately supplied graph.

## Proof

[Column identity](src/rectangle_partial_injection.miz#L54). For each $bSc$,
we have $aTc\iff aRb$ for every $a$. The edge $bSc$ supplies a witness
in one direction. In the other, any witness $d$ satisfies $dSc$, forcing
$d=b$. Only uniqueness of the source is needed from partial injectivity.

[Preservation](src/rectangle_partial_injection.miz#L115). Given $xTc$,
$zTc$ and $zTe$, take witnesses $b,d$ for the first and last edges.
The column identity at $bSc$ gives $zRb$. Complete the corner in $R$
to get $xRd$, then use $dSe$ to obtain $xTe$.

[Reflection](src/rectangle_partial_injection.miz#L181). Given $xRb$,
$zRb$ and $zRd$, coverage gives $bSc$ and $dSe$. Use the same $c$ for
both edges into $b$. Completing $xTc,zTc,zTe$ gives $xTe$, and the
column identity at $dSe$ gives $xRd$.

Coverage matters. Take $R=\{(0,0),(1,0),(1,1)\}$ and $S=\{(0,0)\}$.
The missing corner $(0,1)$ breaks rectangularity of $R$. The composite
has just one occupied column and is rectangular.

## Distinction from B75

[B75](https://github.com/aabaa/mizar-evo-base/blob/569a03bf986c376ab9bf566b00f85a24dff914a3/foundation/row_equality_after_composition.md)
compares two specified rows. Equal rows stay equal under any composition.
For reflection of row equality, B75 allows each $b\in B$ to have a
private output alongside shared outputs. B84 instead asks whether every
three-edge corner can be completed. A shared output can create a new
overlap between disjoint rows.

For example, let $R$ be the identity on $\{0,1\}$ and let the two rows
of $S$ be $\{p,s\}$ and $\{q,s\}$ for distinct $p,q,s$. Both have a
private output, yet $R;S$ has edges $(0,s),(1,s),(1,q)$ and lacks
$(0,q)$. Thus B75's private-output condition alone cannot give B84
preservation. B84 reflection allows $S$ to be undefined outside the range
of $R$.

## Local comparison

The initial screen covered 325 saved comparisons in 82 series. The other
corner results concern row overlap and converse (B76), the converse
triple product (B79), cuts (B80), intersection and separated union (B81),
and coordinate products (B82). No duplicate was found. Prior STOPs remain
closed.

Direct finite checks covered 32,626 pairs of relations and partial
injections with all three carrier sizes independently ranging from zero
through three. All 10,282 preservation cases and 3,262 guarded reflection
cases passed. Omitting coverage gave 13,444 failures of reflection.

| Comparison 001 | Recorded value |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement SHA-256 | `92b4f9174a5d76427da7bb72bae6553b5ae766bb5ad0100b671b12e9c1dae664` |
| Module SHA-256 | `511cd2bc06a7414ff3afbb64490eaba5cb5fa57aeb87a8b0310584b7373fe70f` |

Locked, offline metadata and the sole verification exited 0 with empty
stderr. Verification returned `success=true`. All seven inputs matched
across four snapshots. The fixed processor record and source guard
document the six-atom limit. No independent build attestation or runtime
atom trace is available.

Local draft pending independent review. No replay, pin change, Kernel
change, formal Gate or admission.
