# B92 · Deleting one edge from an exact solution

[SingleEdgeDeletion](src/single_edge_deletion.miz#L41) is an original
Base result. Let $R\subseteq A\times B$, $Q\subseteq B\times C$ and
$T\subseteq A\times C$. Assume $R;Q=T$, following $R$ first. Write
$aRb$ for $(a,b)\in R$. For **an edge** $bQc$, put
$D=Q\setminus\{(b,c)\}$. Then

$$
R;D=T
\quad\Longleftrightarrow\quad
\forall a\,\bigl(aRb\Rightarrow
  \exists b'\in B\,(b'\ne b\land aRb'\land b'Qc)\bigr).
$$

Any supplied solution qualifies. There is no maximality or residual
hypothesis. The [equation](src/single_edge_deletion.miz#L14) compares
all pairs of endpoints. The product bounds exclude nonpair members.

## Proof

**Necessity.** For each $aRb$, the original path through $b$ gives $aTc$.
If $D$ still solves the equation, a path from $a$ to $c$ through $D$
exists. Its middle point $b'$ works because
[$b'Dc$ is equivalent to $b'Qc$ and $b'\ne b$](src/single_edge_deletion.miz#L87).

**Sufficiency.** Take an original path from $a$ to $z$ through $u$.
If $(u,z)\ne(b,c)$, keep $u$. Otherwise $z=c$ and $aRb$, so
[use an alternative for this $a$](src/single_edge_deletion.miz#L171).
Every target edge therefore survives. Conversely,
[every surviving path](src/single_edge_deletion.miz#L269) was already
a path through $Q$ since $D\subseteq Q$.

Different sources can require different witnesses. For example, let
$R=\{(0,b),(1,b),(0,u),(1,v)\}$ and
$Q=\{(b,c),(u,c),(v,c)\}$ for distinct $b,u,v$. After deleting
$(b,c)$, source $0$ uses $u$ and source $1$ uses $v$. Neither point
works for both. The proof makes no simultaneous selection.

## Empty columns and absent edges

- If no $aRb$ exists, the [alternative condition](src/single_edge_deletion.miz#L300)
  is vacuous. Deletion preserves equality even when $bQc$.
- If the $c$ column of $T$ is empty and $bQc$, any $aRb$ would force
  $aTc$. Thus the incoming column at $b$ is empty as well.
- If $bQc$ is false, then $D=Q$ and equality always survives. The
  unguarded equivalence would fail for $R=\{(a,b)\}$ and
  $Q=T=\varnothing$. This also explains why an empty column of $Q$
  requires no alternative.

[SingleEdgeDeletionExists](src/single_edge_deletion.miz#L331) constructs
$D$ separately by bounded Separation from $Q$. The defining law tests
every object for membership in $Q$ and inequality to the one specified
pair. The main theorem derives $D\subseteq B\times C$.

## Local comparison

The duplicate and STOP screen covered 332 saved comparisons in 89 series.
Only the parent modules `relations` and `subset` were imported. B91 was
neither imported nor reverified.

| Item | Identity |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Module SHA-256 | `cd40b0c9b9b8887c120f532ebaa285ccca7d324e39fa89c7951ac10bb0ff64c0` |
| Two statements SHA-256 | `5eb5fb98069322be429d5b67711a6676082c247949f55d0afb0fa00c4a8b1827` |

Comparison 001 was the sole run. Locked, offline metadata and verification
both exited 0 with empty stderr. Verification returned `success=true`.
All seven inputs matched across four hash snapshots. The fixed six-atom
limit was unchanged. No per-step atom trace was available.

A separate finite check enumerated all $R,Q$ on carrier sizes zero
through three with total size at most eight, setting $T=R;Q$. It tested
each pair in the product and one extra value per axis for out-of-bounds
cases. Of 1,168,401 tests, 307,167 removed a present edge. Equality
survived in 151,955 of those cases, including 69,212 with an empty
incoming column. All 861,234 absent-edge tests preserved equality.

Local draft pending independent review. No replay, Kernel or pin changes,
Gate run or admission.
