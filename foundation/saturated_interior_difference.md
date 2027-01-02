# When the joint interior commutes with difference

[SaturatedInteriorDifference](src/saturated_interior_difference.miz#L153-L163)
is an original Base result for N9M11. Let $E,F$ be commuting equivalences
on $A$, with $P=EF=FE$ read left factor first. Let $U,V$ be
$E$-saturated subsets of $A$. Write $K(S)$ for the greatest subset of
$S$ saturated under both relations. For $x\in A$, put
$P[x]=\{z\in A\mid xPz\}$. The upper approximation
$\operatorname{Upper}_P(V)$ consists of the points whose $P$-class meets $V$.

$$
K(U\setminus V)=K(U)\setminus\operatorname{Upper}_P(V).
$$

Replacing $\operatorname{Upper}_P(V)$ by $K(V)$ can only enlarge the
right side. The [exact excess](src/saturated_interior_difference.miz#L906-L926) is

$$
(K(U)\setminus K(V))\setminus K(U\setminus V)
=\{x\in A\mid P[x]\subseteq U,\;
P[x]\cap V\ne\varnothing,\; P[x]\setminus V\ne\varnothing\}.
$$

Thus the two differences [agree exactly when](src/saturated_interior_difference.miz#L928-L981)
no $P$-class contained in $U$ straddles $V$. Every point of such a class
witnesses failure. From each witness $x$ the proof also gives distinct
$a,b\in A$ with $xFa$, $xFb$, $a\in V$ and $b\in U\setminus V$.

For example, let $A$ consist of a two-by-two grid and two isolated
points $c,d$. Take rows for $E$, columns for $F$ and singleton classes
for $c,d$ in both relations. Take $U$ to be the grid plus $c$, and $V$
the top row plus $d$. Then $K(U)=U$, $K(V)=\{d\}$ and
$K(U\setminus V)=\{c\}$. The whole grid is excess. For a bottom-left
source, the two direct targets are top left and bottom left.

## How the proof uses the established conditions

The [common definitions](src/saturated_interior_difference.miz#L3-L74)
match [Base #227](https://github.com/aabaa/mizar-evo-base/blob/998b71c8b371555e48975c29badbd8fa7ea85c1c/foundation/src/maximal_saturated_interior.miz#L3-L74)
and [Base #241](https://github.com/aabaa/mizar-evo-base/blob/897c5af0f0e343bba763a4f0b0398c914c3cb287/foundation/src/joint_saturation_union_additions.miz#L3-L74)
verbatim. [Side, touch, pair and class predicates](src/saturated_interior_difference.miz#L75-L103)
match [#241 lines 88–116](https://github.com/aabaa/mizar-evo-base/blob/897c5af0f0e343bba763a4f0b0398c914c3cb287/foundation/src/joint_saturation_union_additions.miz#L88-L116).
The comparison imports only relations and subset. The proof derives the
needed parent results locally.

As in #241, the theorem takes supplied sets $I,J,H$ satisfying the
product exit test of #227 on $U,V,W=U\setminus V$ respectively. On
each domain $S$ the test retains exactly the points of $S$ with no
$P$-edge into $A\setminus S$. The theorem proves greatestness for all
three sets. [Difference and upper membership](src/saturated_interior_difference.miz#L104-L135)
are expressed pointwise, without assuming existence of new set constructors.

1. [Interior](src/saturated_interior_difference.miz#L174-L545) uses
   [#227 shortening and lifting](https://github.com/aabaa/mizar-evo-base/blob/998b71c8b371555e48975c29badbd8fa7ea85c1c/foundation/src/maximal_saturated_interior.miz#L149-L287)
   in the product-first proof of [#241](https://github.com/aabaa/mizar-evo-base/blob/897c5af0f0e343bba763a4f0b0398c914c3cb287/foundation/src/joint_saturation_union_additions.miz#L158-L498).
   Commutation factors an exit as $xFmEz$. Closure forces $m$ outside
   the domain. Prepending an $E$-loop lifts a direct exit back to $P$.
   An $F$-loop detects every source outside the domain. This gives both
   class tests on all of $A$.
2. [ClosedDifference](src/saturated_interior_difference.miz#L565-L628)
   uses symmetry of $E$ to prevent entry into $V$. After the
   [three applications](src/saturated_interior_difference.miz#L631-L678),
   [Included](src/saturated_interior_difference.miz#L681-L709) applies
   greatestness in $U$ to the jointly saturated $H\subseteq W\subseteq U$.
3. [Side](src/saturated_interior_difference.miz#L718-L782) uses the
   [exit argument of #241](https://github.com/aabaa/mizar-evo-base/blob/897c5af0f0e343bba763a4f0b0398c914c3cb287/foundation/src/joint_saturation_union_additions.miz#L697-L744)
   with just the cover $U\subseteq V\cup W$. For $x\in I$, every
   $P$-exit from $W$ lands in $V$. Conversely every hit on $V$ leaves
   $W$. [EscapeTest and UpperLaw](src/saturated_interior_difference.miz#L785-L878)
   combine this equivalence with $H\subseteq I$.
4. [Sound and Mismatch](src/saturated_interior_difference.miz#L881-L926)
   exclude reverse excess and identify the forward excess. At a mixed
   source, [Targets](src/saturated_interior_difference.miz#L984-L1073)
   uses all three direct tests. There is no $F$-exit from $U$, but there
   are exits from $W$ and $V$. Applying Side in both orders and opening
   both witnesses as in [#241](https://github.com/aabaa/mizar-evo-base/blob/897c5af0f0e343bba763a4f0b0398c914c3cb287/foundation/src/joint_saturation_union_additions.miz#L939-L994)
   gives distinct targets from the same $x$.

## Local comparison

Base `966bd357269e7e20ad62211fa444f634ef034749` and processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` were used for one locked,
offline comparison. Exit 0, `success=true`, empty stderr and seven
unchanged inputs. Proof SHA-256
`ae6d99c6ae6bd01bdd405af445a9f44950e59601238dc1217104818194f246b0`.
The static count was 246 justifications, 15 at the six-atom limit,
and 12 explicit witness introductions. Runtime per-step counts are
unavailable. Independent audit and formal admission remain pending.
