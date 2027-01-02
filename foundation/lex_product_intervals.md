# Closed intervals for the two lexicographic priorities

[LexProductIntervals](src/lex_product_intervals.miz#L78-L87) is an original
Base result for [N7M12](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8295985397).
Let $R,S$ be total orders on $A,B$. Take $p=(a,u)$ and $q=(b,v)$ in
$A\times B$ with $a\le_R b$ and $u\le_S v$. Write $L,M$ for the closed
intervals from $p$ to $q$ with first and second priority, respectively.
Both [intervals](src/lex_product_intervals.miz#L53-L69) are separated from
the same grid. Second priority changes the comparison, keeping the point
encoded as $(x,y)$.

For $I=[a,b]_R$ and $J=[u,v]_S$ the result is

$$
L\cap M=I\times J,\qquad
L=I\times J\iff a=b\ \lor\ (a\ne b\land u=\min_S B\land v=\max_S B).
$$

The [full axis test](src/lex_product_intervals.miz#L71-L76) says
$u\le_S y\le_S v$ for every $y\in B$. The endpoints already belong to
$B$, so the test expresses both extrema without assuming any other
extrema exist. The theorem concerns entire intervals, with no antichain
hypothesis or LXA conclusion.

## Where the prior results enter

The seven-file comparison imports only `.relations` and `.subset`.
The article derives the needed parts of both prior results from their
definitions. Neither prior theorem is added as an assumption.

* [Base #193, LXO1](https://github.com/aabaa/mizar-evo-base/blob/05aaefcd57a7f556d0f75ca932ff55664673c75e/foundation/src/lex_product.miz#L83-L143)
  uses the [order and point tests](src/lex_product_intervals.miz#L5-L44).
  [Compare](src/lex_product_intervals.miz#L103-L147) takes a common coordinate
  in each tie and applies reflexivity. Together the two lex tests are
  equivalent to the product test. First priority alone gives the weak
  first-coordinate comparison. The two instances are
  [from $p$ to $(x,y)$](src/lex_product_intervals.miz#L262-L277) and
  [from $(x,y)$ to $q$](src/lex_product_intervals.miz#L278-L293).
* The combined [Base #138](https://github.com/aabaa/mizar-evo-base/pull/138)
  contains the archived M13 [ProductOrderIntervals](https://github.com/aabaa/mizar-evo-base/blob/cfef7fd5d385d102520f6b4af79939883892174f/foundation/src/product_order_intervals.miz#L20-L212)
  article and note byte for byte. Here [IntervalDef](src/lex_product_intervals.miz#L46-L51)
  and the coordinate rule in [ProductDef](src/lex_product_intervals.miz#L40-L44)
  give [Box](src/lex_product_intervals.miz#L175-L237). On the grid, membership
  in $I\times J$ is equivalent to the lower and upper product comparisons.
  This uses M13's pair argument directly without requiring a product graph.

[Common and Reverse](src/lex_product_intervals.miz#L295-L354) combine these
facts in both directions. [Members](src/lex_product_intervals.miz#L424-L492)
decodes a member of $L$ in the grid and a member of the rectangle in
$I\times J$. [Extensionality](src/lex_product_intervals.miz#L493-L507)
then gives the intersection equality.

## When first priority suffices

For $(x,y)\in L$ the first coordinates satisfy $a\le_R x\le_R b$.
If $a=b$, antisymmetry forces $x=a=b$ and both lex tests compare second
coordinates. If the full axis test holds, the two second-coordinate
bounds hold for every $y$ in the carrier. [Either case](src/lex_product_intervals.miz#L356-L422)
puts the point in the rectangle. The reverse inclusion already follows
from the two-priority argument, giving [sufficiency](src/lex_product_intervals.miz#L508-L522).

Conversely suppose $L=I\times J$ and $a\ne b$, so $a<_R b$. Fix $y\in B$.

| Column | When the point lies in $L$ | What equality forces |
| --- | --- | --- |
| [Right](src/lex_product_intervals.miz#L540-L569) at $(b,y)$ | $y\le_S v$ | $u\le_S y$ |
| [Left](src/lex_product_intervals.miz#L570-L599) at $(a,y)$ | $u\le_S y$ | $y\le_S v$ |

[Totality and transitivity](src/lex_product_intervals.miz#L600-L638) give
either $u\le_S y$ or $y\le_S u\le_S v$. Hence at least one column applies
and both bounds follow. This works even when $a,b$ are adjacent. For
example, with $A=\{0,1\}$ and $B=\{0,1,2\}$ in increasing order, take
$p=(0,1)$ and $q=(1,1)$. The two extra points of $L$ are $(1,0)$ and
$(0,2)$, one for each failed extremum.
