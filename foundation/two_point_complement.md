# Y11 and Y12 · Complementing a two-point graph

[TwoPointGraphComplement](src/two_point_complement.miz#L53) is an original
Base comparison draft. Fix distinct objects $a,b$, a set $A$ and
$F\subseteq P=A\times\{a,b\}$. Write $F_v$ for the fiber described by
$x\in F_v\iff (x,v)\in F$. This is mathematical notation only.

## Y11 · Recovering a function from complementary fibers

The [criterion](src/two_point_complement.miz#L118) says that $F$ is the
graph of a total function exactly when the two fibers are complementary
in $A$. The theorem states both membership equivalences on all objects.
It also gives a [test with supplied sets](src/two_point_complement.miz#L311).
Given $S=F_a$ and $T=A\setminus S$ by exact membership, $T=F_b$ alone
is equivalent to totality and single-valuedness together.

In the forward direction every row in $A$ has an output. The product
bound gives two possibilities and uniqueness excludes taking both.
Outside $A$ both edges are absent. Conversely the one supplied equality
forces exactly one edge at every key. The proof [uses $a$ or $b$ as the
output witness](src/two_point_complement.miz#L200) and
[checks arbitrary outputs](src/two_point_complement.miz#L237) against
the selected edge. The product bound rules out a third value.

## Y12 · Involution on total graphs

For **every supplied set** $C$ the [hypothesis](src/two_point_complement.miz#L73)
is the full law
$$
\forall p\quad p\in C\iff (p\in P\land p\notin F).
$$
It excludes stray edges and nonpairs. The proof derives $C\subseteq P$.
Since $F\subseteq P$, the [reverse law](src/two_point_complement.miz#L422)
holds for every object as well. Thus $F$ itself witnesses the second
complement and any supplied second witness $D$ equals $F$ by extensionality.

For a total function the [two columns exchange](src/two_point_complement.miz#L467),
$C_a=F_b$ and $C_b=F_a$. Applying the converse from Y11 to $C$ proves
it is again a total function. The graph assertion needs no supplied
fiber sets. Neither direction requires surjectivity or an inhabited $A$.

An empty row would become a two-output row and a two-output row would
become empty. With just one target value a total row would become empty.
With three targets it would acquire two outputs. If $A$ is empty both
graphs are empty. Testing edges alone would allow a nonpair in $C$ and
would fail to establish the product bound.

## Vocabulary and overlap

The fixed Base tree supplies [subset](src/subset.miz) and
[ordered pair, unordered pair and product](src/relations.miz).
It exposes no callable difference. As in the W01 and W30 screens, a
construction requiring that operation would be excluded. Here the task
supplies the complements. The six private predicates only abbreviate
formulas. No complement existence theorem, set constructor, axiom or
earlier proof is imported. The dependency for the supplied version is
available, so Y14 was unnecessary.

The offline screen covered 562 distinct names in saved and local
statements, including stopped drafts, plus available legacy extracts
and the first-100 constructor index. No equivalent full result was found.
The legacy screen is partial.

- B43, `FunctionalRelationComplement`, assumes single-valuedness.
  Its inverse-image law specialized to a singleton gives the forward
  fiber observation. The new converse **derives** single-valuedness
  as well as totality. B43 supplies no complementary graph. The earlier
  `PreimageRelativeComplement` assumes a total surjection.
- `RelativeComplement` already gives double complementation as intersection
  with the ambient set. `RelationDifference` supplies an edge cut.
  Neither proves that the cut preserves total functions while exchanging
  the two fibers. These elementary set identities receive no separate claim.
- The stopped `fiber_complement` concerns a direct image and constancy
  within a fiber. B30 concerns a power of an endomap. Y10 concerns
  rectangles inside a total graph. Y13/Y15 test square restrictions,
  antisymmetry and transitivity. Y03 and Y24 concern rectangle partitions
  and cross edges. All previous STOPs remain in force.

## Comparison record

One isolated locked, offline comparison with the unchanged six-atom
limit exited 0 with JSON success and empty stderr. The seven inputs and
executable retained their hashes. The result covers the grouped theorem
in isolation. Independent audit and formal admission remain pending.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement | `87d8d109f2f24e40178784102cd7662aa763f68389397ef98ee8827f9e530443` |
| Module | `00b21a1bf215586dc48d03daf0894ff153e17d7ec11cbf6b74fdefc4e28b7c41` |

Separate finite checks covered all 5,461 bounded relations on source
sizes zero through six, including 127 total functions. For sizes through
three they also tested 34,952 candidate graph witnesses in each direction
and 1,170 candidate fiber complements. These checks carry no proof credit.
