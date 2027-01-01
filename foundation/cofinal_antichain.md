# AF2 · Cofinal antichains and maximal points

[CofinalAntichain](src/cofinal_antichain.miz#L55) is an original result
for supplied sets $C\subseteq U\subseteq A$ and a strict partial order
$<$ on $A$. A point $x$ is maximal in $U$ when $x\in U$ and no $y\in U$
satisfies $x<y$. Write $E$ for the pointwise statement

$$
\forall x\quad (x\in C\iff x\text{ is maximal in }U).
$$

* If $C$ is cofinal in $U$, then $C$ is an antichain iff $E$.
* $E$ alone implies that $C$ is an antichain.
* If every point of $U$ is maximal or lies strictly below a maximal
  point of $U$, then “$C$ is an antichain and cofinal in $U$” iff $E$.

The last hypothesis matters. Take $U=\mathbb N$ in its usual order and
$C=\varnothing$. Each $n$ has the larger point $n+1$, so $E$ holds.
There is no member of $C$ above or equal to $0$. For $U=\varnothing$,
the supplied subset is empty and all three conditions hold vacuously.

## Proof

Suppose $C$ is cofinal. A maximal point of $U$ must belong to $C$,
since the other cofinality alternative would give a higher point of
$C\subseteq U$. Now suppose $C$ is also an antichain. If $x\in C$
and $x<y$ for some $y\in U$, either $y\in C$ or $y<z$ for some
$z\in C$. The first case contradicts the antichain property directly.
In the second, transitivity gives $x<z$, the same contradiction.
Thus $E$ holds.

Conversely, under $E$ a strict comparison between members of $C$
would contradict maximality of the lower member in $U$. If maximal
points cover $U$ as in the third claim, $E$ transfers each supplied
pointwise alternative to membership in $C$ or a higher member of $C$.
This proves cofinality under exactly that additional condition.

The proof uses the strict relation directly. It constructs no set of
maximal points, makes no general existence claim and uses no order on
antichains. All sets are bound at theorem level. The local quantifiers
and witnesses range over objects.

## Comparison

The sole locked, offline comparison on processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned a successful
`verify` event and exit 0. The seven inputs were the workspace manifest
and lock, the Foundation manifest, `lib.rs`, `relations.miz`, `subset.miz`
and `cofinal_antichain.miz`. Their hashes were unchanged. The static
count over 41 justifications reached five atoms with unopened quantifiers
counted as single atoms. The fixed verifier retains its six-atom limit.
This is a local comparison result. Independent admission remains open.
