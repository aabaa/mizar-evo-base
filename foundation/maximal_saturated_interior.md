# The greatest jointly saturated part of an E-saturated domain

[MaximalSaturatedInterior](src/maximal_saturated_interior.miz#L75-L83)
is an original Base result for [Formal #39, N5M04](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8293240391).
Let $E,F$ be equivalences on $A$. The supplied products $P=EF$ and
$Q=FE$ agree, with the left factor acting first. Let $U$ be an
$E$-saturated subset of $A$. Write $X_R(x)$ for the existence of
$z\in A\setminus U$ with $xRz$.

The only condition on the supplied $K$ is the first point test below.
The theorem proves the second test and the greatestness claim.

$$
x\in K \iff x\in U\land \neg X_F(x)
       \iff x\in U\land \neg X_P(x).
$$

Both $E$ and $F$ preserve $K$. Every subset of $U$ preserved by both
lies in $K$. The remainder $U\setminus K$ is $E$-saturated, and **each**
of its points has a direct $F$-edge to a point of $A\setminus U$.
[The predicates](src/maximal_saturated_interior.miz#L61-L73) and the
remainder clause express these statements without constructing any
sets or choosing a simultaneous family of witnesses.

## Why the two tests agree

The [imports and seven predicates](src/maximal_saturated_interior.miz#L3-L52)
match [Base #189](https://github.com/aabaa/mizar-evo-base/blob/956ca24b7135b536e74a12cea5d8b78ff0e57723/foundation/src/commuting_equivalence_saturation.miz#L3-L52)
verbatim. Including [ExitDef](src/maximal_saturated_interior.miz#L53-L59),
lines 3–60 match [Base #212](https://github.com/aabaa/mizar-evo-base/blob/3ea650af84f75923401a308eb837087b1c366bca/foundation/src/commuting_equivalence_boundary.miz#L3-L60).
The proof derives the required instances locally.

| Inference | Hypotheses and use |
| --- | --- |
| [Read the products](src/maximal_saturated_interior.miz#L92-L147) | From #189, `ClosedDef` gives $U\subseteq A$ and the forward closure rule. `CompositeDef` gives the $EF$ path law for $P$. Substituting $P=Q$ in the $FE$ law gives the reverse order. |
| [Shorten a crossing](src/maximal_saturated_interior.miz#L149-L200) | As in [#212, Direct](https://github.com/aabaa/mizar-evo-base/blob/3ea650af84f75923401a308eb837087b1c366bca/foundation/src/commuting_equivalence_boundary.miz#L304-L353), take $xPz$ with $z$ outside $U$. `ViaDef` supplies $m\in A$ with $xFmEz$. If $m\in U$, closure along $mEz$ forces $z\in U$. Thus $m$ itself witnesses $X_F(x)$. |
| [Lift an exit](src/maximal_saturated_interior.miz#L202-L247) | Given $x,y\in A$, $xEy$ and $yFz$ with $z\in A\setminus U$, take $y$ as the $EF$ middle. The product reaches the same $z$. |
| [Identify the interior](src/maximal_saturated_interior.miz#L249-L287) | For $x\in U$, use $x\in A$ and $xEx$ from `EquivalenceDef` and `LoopsDef`. Lifting with $y=x$ is the $F$-inclusion step of [#189, ER2](https://github.com/aabaa/mizar-evo-base/blob/956ca24b7135b536e74a12cea5d8b78ff0e57723/foundation/src/commuting_equivalence_saturation.miz#L386-L427). Combine it with shortening. |

## Why the part is greatest

* [E-saturation](src/maximal_saturated_interior.miz#L289-L353). For
  $x\in K$ and $xEy$ with $y\in A$, closure keeps $y$ in $U$. An
  $F$-exit from $y$ would lift to a forbidden $P$-exit from $x$.
* [F-saturation](src/maximal_saturated_interior.miz#L355-L418). For
  $x\in K$ and $y\in A$ with $xFy$, the point $y$ must lie in $U$. Any
  further $F$-exit from $y$ would also be an exit from $x$ by
  `TransitivityDef`.
* [Containment](src/maximal_saturated_interior.miz#L420-L494). For a
  jointly saturated $C\subseteq U$, every $F$-neighbour in $A$ of a
  point of $C$ lies in $C$, hence in $U$. This inclusion uses only
  the $F$-saturation of $C$.
* [Remainder](src/maximal_saturated_interior.miz#L496-L550). For
  $x\in U\setminus K$, unfold `ExitDef` to recover a direct outside
  witness. If $xEy$ with $y\in A$, closure keeps $y$ in $U$. By
  `SymmetryDef`, $yEx$, so $y\in K$ would force $x\in K$.

For example, take a two-by-two grid with one extra isolated point.
Use rows for $E$, columns for $F$, and singleton classes for the extra
point. Let $U$ contain the top row and the isolated point. Only the
isolated point survives in $K$. From top left, a product exit to bottom
right shortens to an $F$-exit to bottom left. The target must change.

## Local comparison

The sole locked, offline comparison used Base
`966bd357269e7e20ad62211fa444f634ef034749` and processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. It exited 0 with
`success=true`, empty stderr and seven unchanged inputs. The source
SHA-256 is `2c2b7cdf4561aa4481aed8f11aa69c3a0a33a332fa643200969977e4e71aa40c`.
The static check counted 97 justifications, at most six atoms each,
and five explicit witness introductions. Runtime per-step counts are
unavailable. Independent audit and formal admission remain pending.
