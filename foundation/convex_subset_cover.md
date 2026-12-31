# M16 · Covers in a restricted order

[ConvexSubsetCover](src/convex_subset_cover.miz#L67) is an original Base
result. Let $R$ be a partial order on $A$, let $C\subseteq A$, and take
$a,b\in C$. Write $S=R\cap(C\times C)$ and
$I=\{x\in A\mid a<_R x<_R b\}$. Write $a\prec_R b$ when $b$ covers $a$.

* If $a\prec_R b$, then $a\prec_S b$.
* If $C$ is order convex, then $a\prec_S b\iff a\prec_R b$.
* For **any** $C$, including a nonconvex one,

$$
(a\prec_S b \land \neg(a\prec_R b))
\iff
(\exists x\in I\colon x\notin C)\land
(\forall y\in I\colon y\notin C).
$$

For example, in the chain $0<1<2<3$, restricting to $\{0,3\}$ creates
the cover $0\prec_S 3$. Retaining $1$ as well blocks it, even though
$2$ is still outside. The existential clause also matters. For adjacent
endpoints the universal clause holds vacuously and the cover is inherited.

## Proof

[Restriction on pairs](src/convex_subset_cover.miz#L90) gives
$x<_S y$ exactly when $x<_R y$ and $x,y\in C$. Thus any
[restricted intermediate](src/convex_subset_cover.miz#L137) witnesses
failure of an ambient cover. Conversely, [convexity](src/convex_subset_cover.miz#L208)
puts each ambient intermediate in $C$, where the
[same witness](src/convex_subset_cover.miz#L191) rules out a restricted cover.

For a [new cover](src/convex_subset_cover.miz#L261), the endpoints remain
strictly ordered in $R$. Failure of the ambient cover gives a strict
intermediate. Any such point in $C$ would contradict the restricted cover,
so [the witness lies outside](src/convex_subset_cover.miz#L303).
[Conversely](src/convex_subset_cover.miz#L316), given $a<_R x<_R b$,
transitivity gives $a\le_R b$. Equality would force $a=x$ by antisymmetry.
Hence $a<_S b$, and universal exclusion leaves no restricted intermediate.
The witness $x$ still blocks the ambient cover.

## Local comparison

The fixed processor was `b909a5faba5cb31877c17e0d6f6359db3972eb55` with
executable SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
The isolated input contained this module and six unchanged files from
Base `966bd357269e7e20ad62211fa444f634ef034749`. Only `.relations` and
`.subset` are imported. The restriction uses `set_intersection` and
`cartesian_product`. All new declarations before the theorem are predicates.

One `mizar verify --locked --offline --message-format json` comparison
exited 0 with empty stderr. Its complete stdout was

```json
{"command":"verify","error":null,"kind":"command_finished","schema_version":1,"success":true}
```

The executable and all inputs were unchanged. The compared source has
SHA-256 `f939c40565c31a3b1dcd5b8da36fa141a2729846886b47999bec5379c3719323`.
This records a local comparison only. Formal admission remains pending.
