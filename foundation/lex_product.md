# Two lexicographic priorities and the product order

These original Base results address [Formal #39, LXO1/2](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8283376265)
as one group. The [article](src/lex_product.miz) imports only `.relations`
and `.subset`. It uses the point conditions of
[Base #137](https://github.com/aabaa/mizar-evo-base/blob/86a2dadb4cff6c9ed7a211695472b97f98225933/foundation/src/lexicographic_order.miz#L5-L45)
and [Base #138](https://github.com/aabaa/mizar-evo-base/blob/cfef7fd5d385d102520f6b4af79939883892174f/foundation/src/product_cover.miz#L25-L38).
Neither prior theorem is a premise. No order graph is constructed.

Let $R,S$ be partial orders on $A,B$ and let $p=(a,u)$ and $q=(b,v)$
be supplied points of $A\times B$. Strict comparison means weak comparison
with unequal arguments. Write $P$ for the coordinatewise test, $L_1$ for
first priority and $L_2$ for second priority. In the source, $L_2$ uses
the same lexicographic predicate with the orders and coordinates swapped.

| Test from $p$ to $q$ | Condition |
| --- | --- |
| $P$ | $a\le_R b \land u\le_S v$ |
| $L_1$ | $a<_R b \lor (a=b \land u\le_S v)$ |
| $L_2$ | $u<_S v \lor (u=v \land a\le_R b)$ |

## [LXO1 · LexProductIntersection](src/lex_product.miz#L83)

A tie on the priority coordinate has a common value. The proof takes $a$
or $u$ as that value and uses its reflexive edge. Hence $L_1$ implies
$a\le_R b$, and $L_2$ implies $u\le_S v$. Together they imply $P$.
Conversely, under $P$ each priority coordinate either increases strictly
or ties with the other comparison available. Thus $P$ implies both tests.

If $L_1$ holds but $P$ fails, the first coordinate cannot tie, so
$a<_R b$ and $u\not\le_S v$. Those two conditions also suffice.
For $L_2$ the exact condition is $u<_S v$ and $a\not\le_R b$.
The failed weak comparison may mean reversal or incomparability.

## [LXO2 · LexProductConflict](src/lex_product.miz#L146)

Now assume both orders are total and $p\ne q$. If one coordinate ties,
both priorities compare by the other coordinate. Antisymmetry excludes
strict comparisons in opposite directions. If both coordinates change,
each priority follows its own strict coordinate direction. The two strict
lexicographic directions therefore conflict exactly when

$$
(a<_R b \land v<_S u) \lor (b<_R a \land u<_S v).
$$

Each disjunct prevents both product comparisons. Conversely, totality
provides a direction on each coordinate. A tie provides both weak
directions, as witnessed by the shared coordinate, so it cannot prevent
both product comparisons. With neither tie, failure in both product
directions forces the displayed alternatives. This proof is independent
of LXO1.

For example, on two copies of $0<1$, the points $(0,1)$ and $(1,0)$
give a conflict. To see why totality matters, let $a,b$ be incomparable
and fix $u=v$. The two points are product-incomparable and neither
priority gives a strict comparison in either direction.
