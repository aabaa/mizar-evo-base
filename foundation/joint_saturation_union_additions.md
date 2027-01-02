# New points in the joint interior of a union

[JointSaturationUnionAdditions](src/joint_saturation_union_additions.miz#L133-L147)
is an original Base result for [Formal #39, N6M10](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8294648146).
Let $E,F$ be equivalences on $A$ with $P=EF=FE$, the left factor
acting first. Let $U,V$ be $E$-saturated subsets of $A$ and put
$W=U\cup V$. Write $K(S)$ for the greatest subset of $S$ saturated
under both relations.

The theorem proves $K(U)\cup K(V)\subseteq K(W)$. Its
[difference](src/joint_saturation_union_additions.miz#L81-L100)
$D=K(W)\setminus(K(U)\cup K(V))$ is saturated under both relations.
For $x\in A$, write $F[x]=\{y\in A \mid xFy\}$. Then

$$
x\in D \iff
F[x]\subseteq W
\quad\land\quad F[x]\cap(U\setminus V)\ne\varnothing
\quad\land\quad F[x]\cap(V\setminus U)\ne\varnothing.
$$

For example, on a three-row grid take $E$ to mean same row and $F$
same column. Take the first two rows as $U$ and the last two as $V$.
Each individual interior is empty and the union retains the whole grid.
Even a point in the middle row belongs to $D$. Its two direct witnesses
are the top and bottom points in its own column.

## How the proof uses the parents

The [imports and definitions](src/joint_saturation_union_additions.miz#L3-L74)
match [Base #227](https://github.com/aabaa/mizar-evo-base/blob/998b71c8b371555e48975c29badbd8fa7ea85c1c/foundation/src/maximal_saturated_interior.miz#L3-L74)
verbatim, including lines 3–60 of
[Base #212](https://github.com/aabaa/mizar-evo-base/blob/3ea650af84f75923401a308eb837087b1c366bca/foundation/src/commuting_equivalence_boundary.miz#L3-L60).
The proof derives the needed instances locally. The supplied sets
$I,J,H$ satisfy only the product test of #227 for $U,V,W$ respectively.
For each $S$ that test retains $x\in S$ exactly when no $P$-edge from
$x$ reaches $A\setminus S$.

1. [Read the products and shorten an exit](src/joint_saturation_union_additions.miz#L158-L239).
   As in [#212, Direct](https://github.com/aabaa/mizar-evo-base/blob/3ea650af84f75923401a308eb837087b1c366bca/foundation/src/commuting_equivalence_boundary.miz#L304-L353),
   substitution of $P=Q$ in the $FE$ product law gives $xFmEz$ for
   $xPz$. If $z$ lies outside $S$, then $m$ lies outside by
   $E$-saturation. The direct $F$-edge ends at $m$.
2. [Derive the direct test](src/joint_saturation_union_additions.miz#L241-L306).
   Prepending an $E$-loop lifts a direct exit to a product exit.
   This uses [#227, Shorten and Lift](https://github.com/aabaa/mizar-evo-base/blob/998b71c8b371555e48975c29badbd8fa7ea85c1c/foundation/src/maximal_saturated_interior.miz#L149-L287)
   starting with the product description. The [F-loop argument](src/joint_saturation_union_additions.miz#L471-L498)
   gives $x\in K(S)\iff F[x]\subseteq S$ on all of $A$, including
   sources outside $S$.
3. [Prove greatestness](src/joint_saturation_union_additions.miz#L308-L469)
   as in [#227, StableE through Greatest](https://github.com/aabaa/mizar-evo-base/blob/998b71c8b371555e48975c29badbd8fa7ea85c1c/foundation/src/maximal_saturated_interior.miz#L289-L494).
   An $F$-exit after an $E$-step would be a product exit.
   Transitivity handles an $F$-step. Every jointly saturated
   subdomain is free of direct exits.
4. [Prove closure of the union and apply the lemma three times](src/joint_saturation_union_additions.miz#L506-L614).
   Both old parts are jointly saturated subsets of $W$, so
   [greatestness gives inclusion](src/joint_saturation_union_additions.miz#L617-L695).

## Identifying the added points

[Escapes](src/joint_saturation_union_additions.miz#L768-L829) uses all
three direct tests. Membership in $D$ means no exit from $W$ and an
exit from each of $U,V$. Under the first condition, [Side](src/joint_saturation_union_additions.miz#L698-L766)
places an exit from $V$ in $U\setminus V$ and conversely. Swapping
the domains handles the other side.

[Stability](src/joint_saturation_union_additions.miz#L835-L937) follows
by going forward in $H$ and using symmetry to rule out entry into $I$
or $J$. [The final pair](src/joint_saturation_union_additions.miz#L940-L994)
has the same source $x$ on both edges. Its targets differ because only
the first belongs to $U$. Either target may equal $x$.

## Local comparison

The sole locked, offline comparison used Base
`966bd357269e7e20ad62211fa444f634ef034749` and processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. It exited 0 with
`success=true`, empty stderr and seven unchanged inputs. Proof SHA-256
`630edd0139b2eb16ffb66ed0c8f6b0b1f9bca88d7fc960d40505599f696ff9df`.
The static check counted 226 justifications, 18 at the six-atom limit,
and 11 explicit witness introductions. Runtime per-step counts are
unavailable. Independent audit and formal admission remain pending.
