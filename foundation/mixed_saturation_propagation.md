# Mixed classes under symmetric difference

[MixedSaturationPropagation](src/mixed_saturation_propagation.miz#L170-L189)
is an original Base candidate for N13M03. Let $E,F$ be commuting
equivalences on $A$, with $P=EF=FE$ read left factor first. Let
$U,V$ be $E$-saturated subsets of $A$ and supply $W=U\triangle V$.
Then $W$ is also $E$-saturated. Write $B(S)$ for the union of all
$P$-classes meeting both $S$ and $A\setminus S$. The theorem gives

$$
L=B(U)\triangle B(V)\ \subseteq\ B(W)\ \subseteq\ B(U)\cup B(V)=H.
$$

On a class mixed for exactly one input, all three regions contain
the class. On a class mixed for neither, all three miss it.
Only classes $T$ mixed for **both** inputs contribute to a gap.

| Restrictions on such a class $T$ | $T\cap W$ | Gap containing $T$ |
| --- | --- | --- |
| $T\cap V=T\cap U$ | Empty | $H\setminus B(W)$ |
| $T\cap V=T\setminus U$ | All of $T$ | $H\setminus B(W)$ |
| Neither | A nonempty proper subset of $T$ | $B(W)\setminus L$ |

**Lower equality** holds iff every jointly mixed class has equal or
complementary restrictions. **Upper equality** holds iff no jointly
mixed class has either pattern. The choice can vary by class. Both
equalities hold iff there is no jointly mixed class.

For example, let $E$ be equality and let the $F$-classes be
$\{a,b,c\}$ and $\{d,e\}$. With $U=\{a,d\}$ and $V=\{b,d\}$,
both classes are jointly mixed. The first gives the lower gap and
the second gives the upper gap. Thus $L=\varnothing$,
$B(W)=\{a,b,c\}$ and $H=A$.

## Source dependencies and proof

The seven inputs allow only the relations and subset imports. The
candidate rederives the required arguments locally. It expresses
[inclusions, differences and equality](src/mixed_saturation_propagation.miz#L111-L180)
by membership on $A$, the common carrier of all three regions.
No interior sets or additional existence hypotheses are required.

1. [Base #289](https://github.com/aabaa/mizar-evo-base/blob/14cea9e77216a2ffdb64b8a246c60329607482bb/foundation/src/saturated_interior_symmetric_difference.miz#L159-L199)
   supplies the hypotheses in lines 160–163 and the commuting product
   rule in 189–199. Its definitions in 3–60, 96–102 and 118–130 appear
   [here](src/mixed_saturation_propagation.miz#L3-L80).
   [ClosedDelta](https://github.com/aabaa/mizar-evo-base/blob/14cea9e77216a2ffdb64b8a246c60329607482bb/foundation/src/saturated_interior_symmetric_difference.miz#L663-L747)
   is [rederived](src/mixed_saturation_propagation.miz#L379-L467)
   using symmetry of $E$ and closure of both inputs to preserve both
   membership bits along an $E$-edge.
2. [Base #304](https://github.com/aabaa/mizar-evo-base/blob/6b7d8a255ac57dbec69ef57033019f4677821454/foundation/src/saturated_interior_complement.miz#L130-L157)
   supplies the [mixed, same and opposite tests](src/mixed_saturation_propagation.miz#L81-L102).
   Its [product loop](https://github.com/aabaa/mizar-evo-base/blob/6b7d8a255ac57dbec69ef57033019f4677821454/foundation/src/saturated_interior_complement.miz#L719-L745)
   uses both factors' reflexivity. [Backward and ProductLoops](src/mixed_saturation_propagation.miz#L199-L238)
   use the $FE$ order via $P=Q$. In [ConstantRow](src/mixed_saturation_propagation.miz#L240-L299),
   a target disagreeing with the source would supply a hit and an exit
   together with that loop.
3. [Propagate](src/mixed_saturation_propagation.miz#L301-L377) applies
   the calculation of #289 lines 724–744 to two constant restrictions.
   Membership in their symmetric difference is constant along the same
   row. A hit and an exit would then force opposite answers at the source.
   [Three applications](src/mixed_saturation_propagation.miz#L585-L642)
   use $W=U\triangle V$, $U=V\triangle W$ and $V=U\triangle W$.
   The first gives the upper bound. The other two exclude a uniform
   $W$ when exactly one input is mixed.
4. [LocalTest from #304](https://github.com/aabaa/mizar-evo-base/blob/6b7d8a255ac57dbec69ef57033019f4677821454/foundation/src/saturated_interior_complement.miz#L1193-L1307)
   is [rederived for the supplied $W$](src/mixed_saturation_propagation.miz#L469-L583).
   No hit on $W$ means equality throughout the class. No exit means
   complementarity throughout it. [Cancellation and both gaps](src/mixed_saturation_propagation.miz#L644-L683)
   combine this disjunction with the bounds.
   [LowerPoint through UpperLaw](src/mixed_saturation_propagation.miz#L685-L827)
   lift the two pointwise equivalences to both global equality criteria.

## Saved comparison

The sole locked offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned exit 0, JSON
success, empty stderr and seven unchanged inputs. Proof SHA-256
`a7f955cfc225ec00e5f8b4f25321f686b975c7821c4784b57e2b6e5415d846f6`.
All 163 justifications are reachable, with 20 at the static maximum
of six atoms and five explicit witnesses. Runtime atom counts are
unavailable. A separate finite check on carriers through size five
covered 136,333 ordered pairs, including 960 with both inclusions
strict. Independent audit and formal admission remain pending.
