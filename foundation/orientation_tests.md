# Y14 · What edge directions can be recovered?

[OrientationProbe](src/orientation_tests.miz#L7) is an original Base comparison
draft. For objects $x,y$ take $P=\{(x,y),(y,x)\}$. For a set $T$ observe
whether $P\cap T$ is empty and whether $P\subseteq T$. Both observations
ignore the direction in which we name the pair.

| Directions present | Empty | Full |
| --- | --- | --- |
| Neither | Yes | No |
| Just one | No | No |
| Both | No | Yes |

For $x=y$ the two slots coincide. A loop makes the probe full and its
absence makes it empty. All statements concern arbitrary sets of objects.
Extra objects outside the probe make no difference.

## Local classification and a common orientation

The [two membership tests](src/orientation_tests.miz#L40) follow by checking
each of the two possible members of $P$. The empty test alone tells us
whether either direction occurs. Given agreement on this test, agreement
on fullness is equivalent to the directed membership bits matching in the
same order or in reverse order. When exactly one direction occurs, either
alignment is possible across different pairs.

The [last clause](src/orientation_tests.miz#L209) tests whether the change at
a reference edge $(x,y)$ also explains the change on a singly occupied
pair $\{z,w\}$. Compare the truth values of $xRy$ and $zRw$. They agree
exactly when $xSy$ and $zSw$ agree if and only if the two bits changed
together or both stayed fixed. Single occupancy determines the reverse
bit at $(w,z)$ as well.

Consequently, for two graphs on the same carrier with matching observations
everywhere, pick any singly occupied pair as reference. Agreement in this
relative test at every singly occupied pair gives one global choice of
equality or converse. Empty and full pairs are fixed under reversal. If
there is no singly occupied pair, the graphs already coincide. This global
consequence uses the graph bounds to exclude stray objects.

## Distinction from the stopped work

Take $R=\{(0,1),(1,2)\}$ and $S=\{(1,0),(1,2)\}$. Every observation
agrees. Their directed restrictions to $\{0,1\}$ differ, and reversing
all of $R$ changes the second edge too. The relative test detects this
disagreement at $(1,2)$ with reference $(0,1)$.

* Y13's stopped pair-square test retains the entire directed restriction.
  Y15 tests antisymmetry and transitivity on small sets. Neither gives this
  classification of information lost under independent reversals.
* M02 and M03 concern reflexive symmetric closure and its interaction with
  intersection. Adding the reverse of a single edge leaves that closure
  unchanged but changes the full test. The empty test also sees missing loops.
* FieldSquare and RestrictedConnectedness test comparability. The two-edge
  projection and functionality results concern particular small graphs.
  UnorderedPairEquality compares objects. These give no relative direction
  criterion for two relations.

The offline screen covered 563 distinct theorem names in Git objects,
local drafts, saved statements and reference material, including STOPs.
The available legacy articles were incomplete. No global novelty or MML
coverage claim follows.

## Comparison

Y19–21 remained outside the comparison. The fixed Base has no published
equivalence predicate. The checker compares a repeated quantified assumption
by binder identity in ordinary proofs. The split draft needs such assumptions
for the relation laws, supplied parts and exact candidate. I interpreted the
predicate restriction to exclude private declarations too. The fallback
uses only [relations](src/relations.miz) and [subset](src/subset.miz).

One locked offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with the prebuilt processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned exit 0, JSON success
and empty stderr. The six-atom guard was unchanged. All seven inputs and
the executable retained their hashes. The module SHA-256 is
`1cac572d36b3f84830ca27ea2e39086b6b92419caf736eed9a63774beff9a9e5`.
This is package-level evidence only. Independent review and admission remain pending.

Separate enumeration covered all 262,405 ordered pairs of graphs on labeled
carriers of sizes zero through three. Of 1,755 pairs with matching observations,
768 required different choices on different pairs of vertices.
