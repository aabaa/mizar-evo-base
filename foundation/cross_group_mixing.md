# N3M05 · When mixing first appears across two groups

[CrossGroupMixing](src/cross_group_mixing.miz#L54-L61) takes the two
supplied laws $xTy \iff xRy \lor xSy$ and $x\in W \iff x\in U \lor x\in V$.
Here $xAy$ means that the ordered pair belongs to $A$. Fix any attribute
$y$. A group shares $A$ at $y$ if every member has the $A$ edge to $y$.
It is [mixed](src/cross_group_mixing.miz#L26-L40) if every member has at
least one edge and there are both an $R$-only and an $S$-only member.

**Mixing occurs on $W$ and on neither group exactly in these two cases.**
Each entry describes sharing at the same $y$.

| $U$ | $V$ | All $R$-only rows in $W$ | All $S$-only rows in $W$ |
|---|---|---|---|
| Shares $R$, fails $S$ | Shares $S$, fails $R$ | $U\setminus V$ | $V\setminus U$ |
| Shares $S$, fails $R$ | Shares $R$, fails $S$ | $V\setminus U$ | $U\setminus V$ |

Each kind of exclusive row occurs at least once. The last two columns give their
locations. Other rows in either difference may have both edges.
Every member of $U\cap V$ has both edges.

## How the two union laws interact

This original Base proof follows [Formal #39, item 5](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8290531160).
Only `.relations` and `.subset` are imported. The two saved candidates
share `SharedDef`. Their `UnionDef` labels become `EdgeUnionDef` and
`InputUnionDef` with the original bodies. The proof derives the needed
laws locally.

1. [#199 Sharing](https://github.com/aabaa/mizar-evo-base/blob/09cf89a17641126540baae272cb1ebc1a585bc1c/foundation/src/input_union.miz#L94-L143)
   gives the joint sharing test. [Groups](src/cross_group_mixing.miz#L71-L123)
   restricts a shared column on $W$ to both groups and combines their
   rows back. [JoinT, JoinR and JoinS](src/cross_group_mixing.miz#L266-L271)
   apply this separately to all three relations.
2. [#194 Sharing](https://github.com/aabaa/mizar-evo-base/blob/c31ddba4f6f1ea889aece0cade939744c708e990/foundation/src/attribute_union.miz#L159-L220)
   identifies mixing with sharing $T$ and failing both $R$ and $S$.
   [Exclusive and Sharing](src/cross_group_mixing.miz#L125-L216) use
   #194's coverage and exclusive-row predicates. Under coverage each
   missing edge forces the opposite edge. [Lift and Uniform](src/cross_group_mixing.miz#L218-L257)
   conclude that sharing $T$ without mixing is equivalent to sharing
   at least one of $R,S$.
3. [Criterion](src/cross_group_mixing.miz#L259-L325) applies the mixed
   test to $W$ and Uniform to $U,V$. Each group must share a side.
   Sharing the same side would make it shared on $W$, which mixing
   forbids. Thus each group shares exactly one side and their choices
   are opposite. Conversely either orientation supplies $T$ on both
   groups and rules out each individual relation on $W$.
4. [Locate](src/cross_group_mixing.miz#L327-L374) refines
   [#199 Nonholder](https://github.com/aabaa/mizar-evo-base/blob/09cf89a17641126540baae272cb1ebc1a585bc1c/foundation/src/input_union.miz#L277-L304).
   When $U$ shares $A$ and fails $B$, a missing $B$ edge in $U$ gives
   an $A$-only row. Sharing $B$ on $V$ excludes that row and every
   other such row from $V$. [Positions](src/cross_group_mixing.miz#L376-L405)
   applies Locate twice and tests both sharing laws at each common row.
   Its arbitrary $(A,B)$ covers $(R,S)$ and $(S,R)$.

An empty group shares both relations vacuously. Neither orientation can
hold, and the union has the same mixing test as the other group.
Containment also prevents first mixing because one required difference
is empty. Overlap is possible. For example, take $U=\{a,c\}$ and
$V=\{b,c\}$ with $a$ having only $R$, $b$ only $S$, and $c$ both.
Removing either edge at $c$ makes one individual group mixed.

## Comparison scope

The sole locked, offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned JSON success,
exit 0 and empty stderr. All seven input hashes were unchanged.
The structural check counted 93 justifications, each within six atoms.
Independent saved-evidence audit and formal admission remain pending.
