# When the union of the two lexicographic intervals is the product

[LexUnionProductInterval](src/lex_union_product_interval.miz#L159-L170)
is an original Base result for N9M07. Let $R,S$ be total orders on $A,B$
and take $p=(a,u),q=(b,v)$ in $A\times B$ with $a\le_R b$ and $u\le_S v$.
Write $I=[a,b]_R$, $J=[u,v]_S$ and $P=I\times J$. Let $L,M$ be the closed
intervals from $p$ to $q$ with first and second priority respectively.
Both use the same encoding $(x,y)$.

## Classification

Classify each axis as collapsed (equal endpoints), adjacent (distinct
endpoints with no strict interior point), or having a strict interior
point. A point is exterior if it belongs to the carrier and lies below the
lower endpoint or above the upper endpoint. Write $E_A,E_B$ for existence
of an exterior point on the respective axes.

The table gives the necessary and sufficient condition for $L\cup M=P$.
The [obstruction test](src/lex_union_product_interval.miz#L84-L124)
pairs an interior point or adjacent endpoints on the priority axis with
an exterior point on the other axis. Neither priority may have an obstruction.

| First axis | Second collapsed | Second adjacent | Second has interior |
| --- | --- | --- | --- |
| Collapsed | Always | $\neg E_A$ | $\neg E_A$ |
| Adjacent | $\neg E_B$ | $\neg E_A\land\neg E_B$ | $\neg E_A\land\neg E_B$ |
| Has interior | $\neg E_B$ | $\neg E_A\land\neg E_B$ | $\neg E_A\land\neg E_B$ |

Equivalently, $(a=b\lor J=B)\land(u=v\lor I=A)$. If only the first
axis collapses, equality requires $A=\{a\}$. If only the second collapses,
it requires $B=\{u\}$. With both collapsed the union is $\{p\}$.
An empty carrier admits no endpoints.

The four existence flags alone cannot distinguish a tie from adjacency.
For instance, on $A=B=\{0,1,2\}$ in increasing order, take $p=(0,1)$.
Both $q=p$ and $q=(1,1)$ give no interior points and exterior points on
both axes. The first union is exact. The second contains $(1,0)$ outside $P$.

## Constructing a surplus point

For each obstruction the table gives a point in the indicated interval
outside $P$. Use any strict interior point $r$ of $I$ or $s$ of $J$ when
available. Otherwise use the adjacent column.

| Priority | Exterior coordinate | Interior available | Adjacent endpoints |
| --- | --- | --- | --- |
| First | $y<_S u$ | $(r,y)$ | $(b,y)$ |
| First | $v<_S y$ | $(r,y)$ | $(a,y)$ |
| Second | $x<_R a$ | $(x,s)$ | $(x,v)$ |
| Second | $b<_R x$ | $(x,s)$ | $(x,u)$ |

[Build](src/lex_union_product_interval.miz#L294-L446) proves the common
construction. A strict interior coordinate wins both lex comparisons.
At adjacent endpoints one comparison is strict. The other is a tie,
resolved by the secondary bound. For example, $y<_S u\le_S v$ gives
$y\le_S v$ at the right endpoint. [ExtraFirst and ExtraSecond](src/lex_union_product_interval.miz#L761-L894)
apply Build in opposite orientations and explicitly take the ordered
pair. Its exterior coordinate excludes it from the product.

## Use of Base #252

[LexProductIntervals](https://github.com/aabaa/mizar-evo-base/blob/595c7e2963149621df20269c79f952491b54c447/foundation/src/lex_product_intervals.miz#L78-L87)
gives $L\cap M=P$ under exactly these order and endpoint hypotheses.
The seven-input article imports only the relations and subset modules.
It uses [the same nine definitions](src/lex_union_product_interval.miz#L5-L69)
and derives the intersection part locally.

* [Project](src/lex_union_product_interval.miz#L202-L291) bounds the
  priority coordinate. When the endpoints tie, antisymmetry forces that
  coordinate to equal them both. The lex tests then bound the other
  coordinate too. Any failure of the secondary bounds gives an obstruction.
* [Pairs](src/lex_union_product_interval.miz#L485-L592) applies Project in
  both orientations. A common point satisfies both coordinate bounds.
  Conversely, both bounds imply both lex tests at each end.
  [Members](src/lex_union_product_interval.miz#L614-L717) decodes arbitrary
  members on the grid and retains the obstruction for a one-sided hit.
* [Intersection](src/lex_union_product_interval.miz#L719-L734) obtains
  $P=L\cap M$ by extensionality. In [Sufficient](src/lex_union_product_interval.miz#L735-L759)
  the absence of obstructions turns either membership into both.
  The proof substitutes Intersection at line 756 to conclude
  $z\in L\cup M\iff z\in P$, including the reverse inclusion.
  [Different](src/lex_union_product_interval.miz#L895-L905) excludes a
  surplus witness under equality, completing the converse.
