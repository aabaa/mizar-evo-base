# When the joint interior commutes with complement

[SaturatedInteriorComplement](src/saturated_interior_complement.miz#L172-L186)
is an original Base candidate for N12M05. Let $E,F$ be commuting
equivalences on $A$ and write $P=EF=FE$, taking the left step first.
For an $E$-saturated subset $U$ of $A$, let $K(U)$ be the greatest
subset of $U$ saturated under both $E$ and $F$. Take complements in $A$.

A $P$-class $T$ is **mixed** for $U$ when it meets both $U$ and its
complement. The [gap law](src/saturated_interior_complement.miz#L979-L993)
identifies the entire missing set.

$$
A\setminus\bigl(K(U)\cup K(A\setminus U)\bigr)
=\bigcup\{T\in A/P\mid \varnothing\ne T\cap U\subsetneq T\}.
$$

The interiors are disjoint. Hence
[$K(A\setminus U)=A\setminus K(U)$ exactly when $U$ is $P$-saturated](src/saturated_interior_complement.miz#L995-L1073).

## Cancellation in a symmetric difference

Let $V$ also be $E$-saturated and put $W=U\triangle V$.
The [class test](src/saturated_interior_complement.miz#L1195-L1307)
allows the choice between equality and complement to vary by class.

| Restrictions on $T$ | $T\cap W$ |
| --- | --- |
| $T\cap V=T\cap U$ | $\varnothing$ |
| $T\cap V=T\setminus U$ | $T$ |
| Neither | A nonempty proper subset of $T$ |

Thus [$W$ is $P$-saturated](src/saturated_interior_complement.miz#L1346-L1399)
iff every class satisfies one of the first two rows. A mixed $U$ can
satisfy either row. For example, take $E$ to be equality and give $F$
classes $\{a,b\}$ and $\{c,d\}$. With $U=\{a,c\}$ and $V=\{a,d\}$,
the first class has agreement and the second has opposition. Both
classes are mixed for $U$, but $W=\{c,d\}$ is saturated. Here
$K(W)=W$ while $K(U)\triangle K(V)=\varnothing$.

## Proof dependencies

The seven-file comparison imports only relations and subset. The proof
rederives the needed inferences inside the theorem. It takes $C=A\setminus U$
and the two parts $I,J$ specified by the product exit test as supplied sets.
The symmetric-difference conclusion is quantified separately.

1. [Base #274](https://github.com/aabaa/mizar-evo-base/blob/ef849b4fdf5bf2a3330f0176223b4c28c4424e82/foundation/src/saturated_interior_difference.miz#L164-L545)
   supplies the definitions in lines 3–88, 97–103 and 116–122, reproduced
   [here](src/saturated_interior_complement.miz#L3-L102).
   [Interior](src/saturated_interior_complement.miz#L187-L568)
   uses commutation to shorten a product exit to an $F$-exit from an
   $E$-closed set. Reversing an $E$-edge gives closure of $C$.
   [Two applications](src/saturated_interior_complement.miz#L867-L939)
   prove greatestness and the two class tests. The bounds on both
   greatest parts give disjointness.
2. [The upper law of #274](https://github.com/aabaa/mizar-evo-base/blob/ef849b4fdf5bf2a3330f0176223b4c28c4424e82/foundation/src/saturated_interior_difference.miz#L785-L878)
   specializes to $A\setminus U$. No class exits $A$, so an exit from $C$
   is a hit on $U$. [UpperLaw and Gap](src/saturated_interior_complement.miz#L942-L993)
   combine this with the test for $I$. The new [saturation proof](src/saturated_interior_complement.miz#L672-L849)
   reverses an $EF$ path as an $FE$ path to pull a hit back to the source.
   Conversely a loop supplies the hit at any point of $U$ with an exit.
3. [Base #289](https://github.com/aabaa/mizar-evo-base/blob/14cea9e77216a2ffdb64b8a246c60329607482bb/foundation/src/saturated_interior_symmetric_difference.miz#L118-L143)
   supplies the [exclusive membership, local complement and split predicates](src/saturated_interior_complement.miz#L103-L128).
   Its [localized exit argument](https://github.com/aabaa/mizar-evo-base/blob/14cea9e77216a2ffdb64b8a246c60329607482bb/foundation/src/saturated_interior_symmetric_difference.miz#L555-L655)
   is [rederived once](src/saturated_interior_complement.miz#L570-L670)
   for both the upper law and the split test. [ClosedDelta and the two local complements](src/saturated_interior_complement.miz#L1083-L1191)
   use #289 lines 663–747 and 806–830. Closure supplies the carrier
   bound for the global test. On a class contained in $W$, the two
   orders turn the exclusive hits of [#289](https://github.com/aabaa/mizar-evo-base/blob/14cea9e77216a2ffdb64b8a246c60329607482bb/foundation/src/saturated_interior_symmetric_difference.miz#L857-L933)
   into a hit and an exit for $U$. Thus [a split occurs exactly in the opposition row with mixed $U$](src/saturated_interior_complement.miz#L1309-L1344).

## Comparison scope

The sole locked offline comparison with processor
b909a5faba5cb31877c17e0d6f6359db3972eb55 returned success with seven
unchanged inputs. Source SHA-256 is
e703f5ca9acd73bcf7d57270e1e6b99e3280d95da927bf10fe100e3e00b876cc.
The static check counted 317 reachable justifications, including 15 at
six atoms, and 16 explicit witnesses. Runtime atom counts are unavailable.
A separate finite check covered 9,335 domains and 136,333 ordered pairs
on carriers through size five. Independent audit and admission remain pending.
