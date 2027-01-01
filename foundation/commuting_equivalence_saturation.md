# Commuting equivalences on a saturated subset

These original Base proofs address [Formal #39, ER1 and ER2](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8282537179).
Both take equivalences $E,F$ on $A$, supplied graphs $P=E;F$ and $Q=F;E$
with $P=Q$, and $U\subseteq A$. The left factor acts first. Write
$V_D(R,S;x,z)$ for the point condition

$$
\exists m\in D\quad xRm\land mSz.
$$

Thus $xPz$ means $x,z\in A$ and $V_A(E,F;x,z)$. The same description
holds with the factors exchanged. A subset is $R$-saturated when
$x\in U$, $y\in A$ and $xRy$ imply $y\in U$. All arguments work with
empty carriers and empty subsets.

## ER1 · Paths between points of U

[CommutingPathRestriction](src/commuting_equivalence_saturation.miz#L54)
assumes $x,z\in U$ and saturation under at least one factor. Then

$$
V_U(E,F;x,z)\iff V_A(E,F;x,z)\iff xPz
\iff V_A(F,E;x,z)\iff V_U(F,E;x,z).
$$

For either order $R,S$, [keep the original witness](src/commuting_equivalence_saturation.miz#L157)
of $xRmSz$. If $U$ is $R$-saturated, use $xRm$. If it is $S$-saturated,
reverse $mSz$ to obtain $zSm$. Either argument puts $m$ in $U$.
Conversely, every witness in $U$ belongs to $A$. Commutation identifies
the two ambient path conditions. The two orders may use different witnesses.

The hypothesis matters even on a two-by-two grid. Let $E$ mean same row
and $F$ same column. Both ambient products relate every pair. Remove
the top right corner to form $U$. From top left to bottom right the
$E;F$ path needs the missing corner, while $F;E$ uses bottom left.

## ER2 · Saturation and whole classes

[CommutingFactorSaturation](src/commuting_equivalence_saturation.miz#L279)
proves that $U$ is $P$-saturated iff it is both $E$- and $F$-saturated.
For the [forward implication](src/commuting_equivalence_saturation.miz#L335),
extend $xEz$ by the loop $zFz$ and prepend the loop $xEx$ to $xFz$.
These are the two point instances of factor inclusion needed here.
For the converse, [the first step](src/commuting_equivalence_saturation.miz#L432)
of $xEmFz$ puts $m$ in $U$. [The second](src/commuting_equivalence_saturation.miz#L478)
puts $z$ in $U$.

Under both saturation conditions, [fix $x\in U$ and allow any object $z$](src/commuting_equivalence_saturation.miz#L534).
The composite law supplies $z\in A$ whenever $xPz$, so the whole
$P$-class lies in $U$. Its point test is

$$
xPz\iff z\in U\land V_U(E,F;x,z)
\iff z\in U\land V_U(F,E;x,z).
$$

In each order the first factor retains the middle witness. In reverse,
the endpoint and witness in $U$ also belong to $A$. ER2 uses its own
two-step argument throughout. Neither theorem constructs a class,
restriction, composite or saturated subset.

## Comparison scope

The [predicate definitions](src/commuting_equivalence_saturation.miz#L6)
come verbatim from the following saved sources.

| Base head | Source used |
| --- | --- |
| [#131 · f0b83408](https://github.com/aabaa/mizar-evo-base/blob/f0b834089bf28c45b7b4ad7d4ddd4b92fc740ca9/foundation/src/equivalence_composition.miz) | B99, LoopsDef through CompositeDef |
| [#132 · 679e6ed7](https://github.com/aabaa/mizar-evo-base/blob/679e6ed7baecb0f6863a3782eb169617100b836a/foundation/src/commuting_equivalence_join.miz) | B100, same six predicates and the endpoint argument for inclusion |
| [#133 · 72f59f76](https://github.com/aabaa/mizar-evo-base/blob/72f59f76d82153bf19d53716c190f988aaf3b056/foundation/src/equivalence_saturation.miz) | B107, ClosedDef |

Only Base's `.relations` and `.subset` are imported. The prior proofs
were checked against saved evidence without replay. The single locked,
offline comparison at Base `966bd357269e7e20ad62211fa444f634ef034749`
with processor `b909a5faba5cb31877c17e0d6f6359db3972eb55` exited 0
with `success=true`, empty stderr and seven unchanged inputs. The new
module's SHA-256 is
`b7df37b41d2346748705b4a86baf0baef40931a190aabbb067af801588236a7f`.
The six-atom bound was checked statically. The verifier supplies no
per-step counts. This is a local comparison only. Independent review
and formal admission remain pending.
