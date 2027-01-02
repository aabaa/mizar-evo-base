# When the joint interior commutes with symmetric difference

[SaturatedInteriorSymmetricDifference](src/saturated_interior_symmetric_difference.miz#L159-L171)
is an original Base result for N11M04. Let $E,F$ be commuting equivalences
on $A$, with $P=EF=FE$ read left factor first. Let $U,V$ be $E$-saturated
subsets of $A$. Write $K(S)$ for the greatest subset of $S$ saturated
under both relations. Put $W=U\triangle V$, $H=K(W)$ and
$R=K(U)\triangle K(V)$.

Each difference is the union of precisely the $P$-classes in its row.

| Difference | Necessary and sufficient condition on a class $T$ |
| --- | --- |
| [$H\setminus R$](src/saturated_interior_symmetric_difference.miz#L857-L933) | $T\subseteq W$ and $T$ meets both $U\setminus V$ and $V\setminus U$. |
| [$R\setminus H$](src/saturated_interior_symmetric_difference.miz#L936-L985) | $T\subseteq U$ and $\varnothing\ne T\cap V\subsetneq T$, or the same condition with $U,V$ exchanged. |

Thus **$H=R$ exactly when neither obstruction occurs on any class**.
The [agreement proof](src/saturated_interior_symmetric_difference.miz#L987-L1075)
also checks points outside $A$, where both sides are empty.

Both differences can occur at once. Take $E$ to be equality and let
$F$ have classes $\{a,b\}$ and $\{c,d\}$. For $U=\{a,c,d\}$ and
$V=\{b,c\}$, the first class splits between the exclusive sides and
the second lies in $U$ but meets $V$ only at $c$. Here $H=\{a,b\}$
and $R=\{c,d\}$.

## How the proof uses the prior results

The theorem takes supplied sets $I,J,H$ satisfying the product exit
test on $U,V,W$. It proves that they are the three greatest parts.
The [symmetric difference predicate](src/saturated_interior_symmetric_difference.miz#L118-L129)
specifies membership for every object. This lets the conclusion express
equality without assuming a new set constructor. Only relations and
subset are imported.

1. [Base #227](https://github.com/aabaa/mizar-evo-base/blob/998b71c8b371555e48975c29badbd8fa7ea85c1c/foundation/src/maximal_saturated_interior.miz#L149-L287)
   shortens a product exit $xFmEz$ using $EF=FE$. If $z$ is outside an
   $E$-closed domain, $m$ must be outside too. An $E$-loop lifts a direct
   $F$-exit to a product exit. [Definitions 3–74](src/saturated_interior_symmetric_difference.miz#L3-L74)
   match #227 verbatim. The [local interior proof](src/saturated_interior_symmetric_difference.miz#L182-L553)
   uses the product-first derivation of [Base #274](https://github.com/aabaa/mizar-evo-base/blob/ef849b4fdf5bf2a3330f0176223b4c28c4424e82/foundation/src/saturated_interior_difference.miz#L174-L545).
   It establishes joint closure and greatestness, then obtains
   $x\in K(S)\iff P[x]\subseteq S$ on $A$ using the direct test and reflexivity.
2. [ClosedDelta](src/saturated_interior_symmetric_difference.miz#L663-L747)
   uses both directions of each $E$-edge to preserve membership in
   $U$ and $V$, hence in $W$. [Three applications](src/saturated_interior_symmetric_difference.miz#L749-L804)
   give the class tests and greatest parts. Their inclusions rule out
   simultaneous membership in $H,I,J$ in [Disjoint](src/saturated_interior_symmetric_difference.miz#L902-L931).
3. [EscapeTest](src/saturated_interior_symmetric_difference.miz#L555-L655)
   localizes [#274's exit and upper laws](https://github.com/aabaa/mizar-evo-base/blob/ef849b4fdf5bf2a3330f0176223b4c28c4424e82/foundation/src/saturated_interior_difference.miz#L785-L878).
   Suppose $P[x]\subseteq B$ and $D$ agrees with $B\setminus C$ on $B$.
   Every exit from $D$ then hits $C\setminus D$, and every hit on $C$
   leaves $D$. The [four instances](src/saturated_interior_symmetric_difference.miz#L806-L854)
   follow from the single membership rule for $W$.
4. With $B=W$, [HitU and HitV](src/saturated_interior_symmetric_difference.miz#L880-L901)
   turn failure of each input to contain the class into a hit on the
   opposite exclusive side. With $B=U$ and $D=W$,
   [WithinU](src/saturated_interior_symmetric_difference.miz#L960-L971) gives
   $x\in I\Rightarrow(x\in H\iff P[x]\cap V=\varnothing)$.
   This restriction matters because $H$ can extend outside $I$.
   Combining the hit with $x\notin J$ gives exactly #274's
   [mixed_inside](src/saturated_interior_symmetric_difference.miz#L96-L109)
   condition. [WithinV](src/saturated_interior_symmetric_difference.miz#L972-L984)
   gives the other orientation. The side, class, upper, mixed and parts
   definitions in lines 75–117 match #274 lines 75–88, 97–103, 116–130
   and 137–143 respectively.

## Local comparison

One locked, offline comparison used Base
`966bd357269e7e20ad62211fa444f634ef034749` and processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. Exit 0, `success=true`,
empty stderr and seven unchanged inputs. Proof SHA-256
`a73adffaed30bd7db5b75c0dc4e04eab39bcb764f2b6ba867a2e45cd09600563`.
The structural check counted 248 justifications, 22 at the six-atom
limit, and ten explicit witness introductions. Runtime per-step counts
are unavailable. A separate finite check covered 136,333 ordered domain
pairs on carriers through size five, including 1,968 cases with both
differences nonempty. Independent audit and formal admission remain pending.
