# B94 · Union and intersection of exact right factors

[ExactSolutionUnionMeet](src/exact_solution_union_meet.miz#L45) is an
original Base draft. Write $aRb$ for $(a,b)\in R$ and follow $R$ first.
Fix $R\subseteq A\times B$ and $T\subseteq A\times C$. Supply two
relations $X,Y\subseteq B\times C$ with $R;X=T=R;Y$. Then

* $R;(X\cup Y)=T$.
* $R;(X\cap Y)=T$ if and only if
  $\forall a,c\ (aTc\Rightarrow \exists b\in B\ (aRb\land bXc\land bYc))$.
* If $R$ is a partial function, $R;(X\cap Y)=T$.

The [equation](src/exact_solution_union_meet.miz#L18) tests every endpoint
pair. The product bounds exclude nonpair members. The proof also
[bounds both outputs](src/exact_solution_union_meet.miz#L64) in $B\times C$.
Existence of an initial solution is a separate question. The theorem
requires neither a residual nor a set of all solutions.

## Witnesses

[Either last edge suffices](src/exact_solution_union_meet.miz#L101).
Given $aRb$ with $b\in B$, use $b$ in the equation for $X$ when $bXc$,
or in the equation for $Y$ when $bYc$. This excludes extra edges for
both operations. For the [union](src/exact_solution_union_meet.miz#L146),
every $aTc$ already has a path through $X$. Keep its middle point.

For the intersection, [open a path](src/exact_solution_union_meet.miz#L214)
and read both last edges at the same $b$. Conversely,
[use the shared point](src/exact_solution_union_meet.miz#L260) to build
the path through the intersection. When $R$ is
[single-valued](src/exact_solution_union_meet.miz#L335), the equations
give paths $aRbXc$ and $aRdYc$ independently. Then $b=d$, so $bYc$.
This works locally at each target edge, including when $R$ is undefined
on other rows. An empty target makes the coverage condition vacuous.

For example, take distinct $b,d$ and let $R=\{(a,b),(a,d)\}$,
$X=\{(b,c)\}$ and $Y=\{(d,c)\}$. Both factors yield $T=\{(a,c)\}$,
but their intersection is empty. The two witnesses cannot be combined.

## Local evidence

The prior screen covered 330 saved comparisons in 87 series and 284
theorem names, including the 18 series ending nonzero. No equivalent
target was found. The earlier preimage intersection law explains the
functional case column by column. B91 concerns existence of a solution.
Only the parent modules `.relations` and `.subset` are imported.

The sole comparison 001 used locked, offline metadata and verification.
Both exited 0 with empty stderr and verification reported `success=true`.
All seven package files matched across four SHA-256 snapshots.

| Item | Identity |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Module SHA-256 | `ca178e2cc1dca3d7a46816c8341922b52bef5adb4c29410b93687a1054079b8d` |
| Statement SHA-256 | `a09393f746cb4372c909a3a981716718bf9e13f49cbb10f99780d464d57bc9ca` |

Finite checks grouped all factors by their composite for carrier sizes
zero through three with sum at most seven. Among 1,063,971 ordered pairs
of solutions, 185,382 intersections lost an edge, exactly when shared
coverage failed. All 670,846 pairs with single-valued $R$ passed.

The fixed processor retains the six-atom limit. Its identity relies on
the saved executable digest and provenance record. No independent build
attestation or per-step atom trace is available. Local draft pending
independent review. No previous replay, Kernel change, Gate run, pin
change or admission.
