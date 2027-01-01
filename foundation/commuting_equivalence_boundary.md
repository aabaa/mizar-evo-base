# Crossing an E-saturated boundary

[CommutingEquivalenceBoundary](src/commuting_equivalence_boundary.miz#L68-L80)
is an original Base result for [Formal #39, N2M14](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8289282210).
Let $E,F$ be equivalences on $A$. The supplied graphs $P=E;F$ and
$Q=F;E$ are equal, with the left factor acting first. Fix an $E$-saturated
$U\subseteq A$ and $x\in U$.

For every $z\notin U$ with $xPz$, **both orders have witnesses**.
Every $m\in A$ with $xEmFz$ lies in $U$. Every $m\in A$ with $xFmEz$
lies outside $U$.

Write [exit](src/commuting_equivalence_boundary.miz#L53-L66) as
$X_R(u)\iff\exists t\in A\setminus U\;uRt$. Then

$$
X_P(x)\iff
\bigl(\exists m\in A\; (xEm\land X_F(m))\bigr)
\iff X_F(x).
$$

The final exit can change the target. On a two-by-two grid take $E$ to
mean same row, $F$ same column and $U$ the top row. Both products are
universal. From top left to bottom right the forward middle is top right.
The reverse middle is bottom left, the only direct $F$-exit from top left.

## Proof and dependencies

The [imports and seven predicates](src/commuting_equivalence_boundary.miz#L3-L52)
match [Base #189, lines 3–52](https://github.com/aabaa/mizar-evo-base/blob/956ca24b7135b536e74a12cea5d8b78ff0e57723/foundation/src/commuting_equivalence_saturation.miz#L3-L52)
verbatim. The proof derives the required point laws from these definitions.
All objects are supplied. Neither a class nor a complement is constructed.

| Step | Use of #189 |
| --- | --- |
| [Read both paths](src/commuting_equivalence_boundary.miz#L90-L115) | `CompositeDef` gives $z\in A$ and `ViaDef` supplies the forward witness. Substituting $P=Q$ in the reverse product supplies a second witness independently of saturation. |
| [Locate every middle](src/commuting_equivalence_boundary.miz#L118-L186) | Given $xEm$, `ClosedDef` puts $m\in U$. For $mEz$, membership of $m$ in $U$ would force $z\in U$. This uses the last edge in its given direction. |
| [Product to class](src/commuting_equivalence_boundary.miz#L189-L239) | Read $xEmFz$ and keep $z$ as the exit from $m$. The first step places $m$ in the class of $x$. |
| [Class to product](src/commuting_equivalence_boundary.miz#L241-L301) | Use $U\subseteq A$ from `ClosedDef`. The class point itself witnesses `ViaDef`, so `CompositeDef` gives the exit to the same $z$. |
| [Product to direct exit](src/commuting_equivalence_boundary.miz#L304-L353) | First read $xFmEz$ by commutation. Then apply the last-edge implication above to take $m$ as the outside target. |
| [Direct exit to class](src/commuting_equivalence_boundary.miz#L355-L374) | `EquivalenceDef` and `LoopsDef` give $xEx$. Take $x$ as the class point. |

ER1 in #189 treats two internal endpoints. ER2 compares saturation by
the product with saturation by both factors. [N2M03](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8289254809)
recovers a middle class on the intersection of two domains. Here one
cut separates the two orders, and escape is decided at the given source.
No $F$-saturation or second domain is assumed.

## Local comparison

The only locked, offline run used Base `966bd357269e7e20ad62211fa444f634ef034749`
and processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`. It exited 0
with `success=true`, empty stderr and seven unchanged inputs. The module
SHA-256 is `795297a777dea4189ce18f78fb3466fd44c41c9bbb726f3a0c40455ad67467a8`.
The static audit counted 56 justifications with at most six atoms each
and six explicit witness introductions. Runtime per-step counts are
unavailable. Independent audit and formal admission remain pending.
