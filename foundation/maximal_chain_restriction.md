# Restricting a common maximal chain

[MaximalChainRestriction](src/maximal_chain_restriction.miz#L100) is an original
Base result for [M05](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8289254809).
Supply partial orders $R,S$ on $A$ with the same comparability on distinct
points, a chain $C$ inclusion-maximal in each order on $A$, and any $U\subseteq A$.
The two orders may orient a pair in opposite directions. Write $B=C\cap U$.
For $T$ equal to $R$ or $S$, write

$$
W_T(x)=\{y\in C\mid x\ne y,\ \neg xTy,\ \neg yTx\}.
$$

This is notation for the point predicate in the proof. No witness set
is required as an input. For each order,

$$
B\text{ is a maximal chain in }U
\iff \forall x\in U\setminus C,\quad W_T(x)\cap U\ne\varnothing.
$$

A **failure point** is an $x\in U\setminus C$ that can be adjoined to
$B$ while keeping a chain. Its original witnesses all lie outside $U$,
and this condition suffices. In fact $W_R(x)=W_S(x)\ne\varnothing$ for
every such outsider, so both orders have exactly the same failure points.

## Proof and exact dependencies

The seven inputs allow only the existing relations and subset imports.
The proof derives the needed implications locally. Neither prior theorem
nor the restriction criterion is an assumption.

| Fixed Base source | Local use |
| --- | --- |
| [#180 at ef37a8a, lines 5–34 and 39–43](https://github.com/aabaa/mizar-evo-base/blob/ef37a8ae00cf2fa4ce99b300960139f89925e5f9/foundation/src/comparability_invariance.miz#L5) | The order and agreement definitions at lines 5–28 and the [incomparable pair and witness](src/maximal_chain_restriction.miz#L66) supply the obstruction in Rows, Same and Loss. |
| [#180, lines 101–105 and 127–129](https://github.com/aabaa/mizar-evo-base/blob/ef37a8ae00cf2fa4ce99b300960139f89925e5f9/foundation/src/comparability_invariance.miz#L101) | [Pairs and Domain](src/maximal_chain_restriction.miz#L118) give [Same](src/maximal_chain_restriction.miz#L280) the comparison rule at lines 296–298 for every original member, including removed members. |
| [#185 at 18a9587, lines 46–56 and 83–86](https://github.com/aabaa/mizar-evo-base/blob/18a9587b2e9a1b744b74d59dd46aab27a65e90ba/foundation/src/common_orientation.miz#L46) | [Linked pairs, positive rows and chains](src/maximal_chain_restriction.miz#L30) express addability. [Rows](src/maximal_chain_restriction.miz#L131) equates a positive row with absence of a #180 witness. A failed comparison itself supplies the witness at line 164. |
| [#185, lines 114–124 and 126–129](https://github.com/aabaa/mizar-evo-base/blob/18a9587b2e9a1b744b74d59dd46aab27a65e90ba/foundation/src/common_orientation.miz#L114) | [The marked extension test](src/maximal_chain_restriction.miz#L49) defines inclusion maximality. [Criterion](src/maximal_chain_restriction.miz#L177) proves the outsider test for any chain in its domain. |

For necessity in Criterion, take the extension base $D=B$ and mark the
proposed point $x$. Maximality forces every addable point to belong to
$B$. Conversely, a point comparable to every member of a larger chain
$D\supseteq B$ is comparable to every member of $B$. An outsider's
witness rules this out. Marking any member of $D\setminus B$ therefore
also excludes every proper chain extension.

[Cut](src/maximal_chain_restriction.miz#L237) restricts each chain row
to $B$ and applies Criterion in $U$, using $U\setminus B=U\setminus C$.
Same transfers each witness and each positive row, which gives
[the maximality equivalence](src/maximal_chain_restriction.miz#L323).
[OriginalGap](src/maximal_chain_restriction.miz#L334) applies Criterion
in $A$ to ensure that each outsider started with a witness.
[Loss](src/maximal_chain_restriction.miz#L351) proves both directions
of the failure test. A surviving witness contradicts addability. If
all witnesses are outside $U$, every retained member passes the row test.

## Boundary cases and use

Take $A=\{a,b,c,x\}$ with $a<_R b<_R c$ and $a<_R x$, and no other
strict comparisons except those forced by transitivity. Let $S$ reverse
$R$. Then $C=\{a,b,c\}$ is maximal in both and $W_R(x)=W_S(x)=\{b,c\}$.
For $U=\{a,b,x\}$ the witness $b$ suffices. For $U=\{a,x\}$ both
witnesses disappear and $x$ extends the remaining singleton. This
distinguishes partial loss from total loss even with opposite directions.

If $U$ is empty, $B$ is maximal vacuously. If $B$ is empty and $U$
inhabited, every point of $U$ is a failure point. An empty original
maximal chain forces $A$ empty. No existence or finiteness premise is used.

The local screen found no equivalent claim in 840 distinct statement
records. #180 transfers a fixed subset between orders. #185 considers
common directions. M08 tests whether deleting one endpoint eliminates
every reversal. Here the domain may lose any number of members and
outsiders, and the criterion tests the surviving incomparable witnesses
of each retained outsider. No cover relation enters the argument.

## Comparison record

The first and only locked, offline comparison against Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned exit 0, JSON
success and empty stderr. The seven input hashes remained unchanged.
The static check counted 79 justifications with at most six atoms each.

Separate enumeration on labelled carriers of sizes zero through five
checked 44,654 ordered pairs of partial orders, 88,036 choices of common
maximal chain across those pairs, and 2,779,059 restrictions. Direct
superset tests found 702,158 nonmaximal restrictions, all predicted by
the witness test. The comparison is closed. Independent audit and
formal admission remain pending.
