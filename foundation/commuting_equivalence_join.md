# B100 · Join and meet of equivalences

Let $E,F$ be equivalences on $A$, ordered by graph inclusion. Write
$P=E;F$ and $Q=F;E$, with the first factor acting first. Then

* $E\cap F$ is the greatest lower bound for every such pair.
* If $P=Q$, then $P$ is the least equivalence on $A$ containing both.

## Graphs and dependencies

The [six predicates](src/commuting_equivalence_join.miz#L6) are verbatim
from the qualified B99 source, SHA-256
`3a1cf93a961608cb65ef993a78db89ad66d06087145b0b35d954002e2eedb916`.
The only imports are Base's `.relations` and `.subset`.

B99's bounded construction supplies the two graphs by separation on
$A\times A$. The [join theorem](src/commuting_equivalence_join.miz#L177)
accepts any realizations satisfying those graph laws. Thus $xPz$ means
$x,z\in A$ and $xEmFz$ for some $m\in A$. The square bound also excludes
nonpairs. [Lift](src/commuting_equivalence_join.miz#L226) uses that
bound to turn implications about edges into inclusions of whole graphs.

The new proof needs only the forward implication from commutation to
equivalence. It proves that implication directly. Neither B99 theorem
is imported or rerun.

## Universal properties

[EquivalenceMeet](src/commuting_equivalence_join.miz#L54) takes
$M=E\cap F$. The bound follows from $M\subseteq E$. Both factors
contain the diagonal, reverse each edge, and contract each two-step
chain in $M$. These three laws therefore hold in $M$. Any set contained
in both factors is contained in $M$.

For the join, [an $E$-edge](src/commuting_equivalence_join.miz#L288)
extends to $xEzFz$ and [an $F$-edge](src/commuting_equivalence_join.miz#L339)
extends to $xExFz$. Thus $P$ contains both factors and inherits the
diagonal. [Leastness](src/commuting_equivalence_join.miz#L392) follows
because any common upper equivalence $R$ contracts $xRmRz$ to $xRz$.
These inclusions hold independently of commutation.

Commutation gives $P$ a [second description](src/commuting_equivalence_join.miz#L198).
Reversing $xEmFz$ gives $zFmEx$, hence $zPx$. For
[transitivity](src/commuting_equivalence_join.miz#L588), suppose
$xPy$ and $yEmFz$. Read $xPy$ as $xFaEy$. Contract $aEyEm$ to obtain
$xFaEm$, hence $xPm$. Read this last edge as $xEbFm$, allowing a new
witness $b$. Contract $bFmFz$ to obtain $xEbFz$, hence $xPz$.
[Append](src/commuting_equivalence_join.miz#L547) proves the contraction
once for either final factor.

All comparisons quantify over individual graphs. No set of all
equivalences is needed. The proof includes the empty carrier.

## Local verification

The single locked, offline comparison used Base
`966bd357269e7e20ad62211fa444f634ef034749` and processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. Metadata and verification
both exited 0 with empty stderr. Verification returned `success=true`.
The pinned source enforces the six-atom limit for propositional
enumeration. The verifier reports no per-step atom counts.

The result is local to B100. Prior HOLD and STOP decisions, including
the formal HOLD on #474, remain unchanged.
