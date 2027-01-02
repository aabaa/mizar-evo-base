# Majority directions of three total orders

[MajorityOrderTriangles](src/majority_order_triangles.miz#L162) is an
original Base candidate for N9M10. Let $P,Q,W$ be three total orders
on the same set $A$. For distinct $x,y$ in $A$, write $x\to y$ if
at least two of the three orders contain $(x,y)$. The votes count
positions in the triple, so the orders may coincide.

Each input contains $(x,x)$ for every $x$ in $A$. The
[direction](src/majority_order_triangles.miz#L108) excludes all such
pairs, and exactly one direction holds on every distinct pair.
This strict relation is transitive if and only if it has no directed
triangle. On every directed triangle each edge has exactly two
supporters, and each order is in the minority on exactly one edge.
The three minority edges are therefore different.

For example, list the points in increasing order in each row.

| Order | Ranking | $x\to y$ | $y\to z$ | $z\to x$ |
| --- | --- | --- | --- | --- |
| $P$ | $x,y,z$ | Yes | Yes | No |
| $Q$ | $y,z,x$ | No | Yes | Yes |
| $W$ | $z,x,y$ | Yes | No | Yes |

The three edges form a cycle. If two orders coincide, their strict
direction wins on every distinct pair and there is no cycle. The
theorem includes empty and singleton carriers and requires no finiteness.

## Proof and use of Base #254

The supplied [#254 proof](https://github.com/aabaa/mizar-evo-base/blob/109ca0e35ffd471d0999844b072ca1f823491a0a/foundation/src/triple_reflexive_reversal.miz)
has SHA-256 `9ad188d735a11cd6cd2e802af9c443b8e55995a552359b0877c8c488deae8aea`.
The seven comparison inputs allow one proof module alongside six shared
files. We derive the needed implication locally using the same definitions.

* [Lines 5–71](src/majority_order_triangles.miz#L5) retain #254 lines
  25–56, 70–75, 85–91 and 107–128. Each order already contains the
  diagonal, so completion leaves it unchanged. Totality supplies common
  support on distinct pairs. Antisymmetry makes each orientation unique.
* [PairLaw](src/majority_order_triangles.miz#L281) specializes the loss
  classification of #254 lines 737–781 to $K=(P\cap Q)\cap W$.
  A supported but nonunanimous direction cannot survive in $K$ in
  either orientation. [Unique](src/majority_order_triangles.miz#L353)
  derives the #254 implication from loss to a unique minority using the
  six directed membership tests. [Two](src/majority_order_triangles.miz#L376)
  uses that minority, forward support and antisymmetry to conclude that
  exactly two orders support the direction.
* [Path](src/majority_order_triangles.miz#L413) rules out $x=z$ on
  $x\to y\to z$ because the reverse of the first edge cannot win.
  Exactly one of $x\to z$ and $z\to x$ wins. Thus failing transitivity
  on this path is equivalent to closing a directed triangle.
* [Edge](src/majority_order_triangles.miz#L506) applies the loss
  classification. The majorities on $y\to z$ and $z\to x$ have a common
  supporter. By transitivity it contains $(y,x)$, so it must reject
  $(x,y)$. This rules out unanimity on $x\to y$ and triggers
  [Count](src/majority_order_triangles.miz#L589). The sole dissenter
  must be that common supporter.
* [Row and Triangles](src/majority_order_triangles.miz#L642) rotate the
  argument. An order dissents on an edge exactly when it supports
  both other edges. These three equivalences force one dissent per
  order. The proof also exhibits the same $K$ losing all three pairs.
