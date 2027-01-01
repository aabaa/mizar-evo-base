# PP · Maximal points in the intersection of two total orders

[CommonMaximalPoints](src/common_maximal.miz#L44) takes two non-strict
total orders $R,S$ on $A$ and a supplied relation $T=R\cap S$. Write
$xRy$ for `ordered_pair(x,y) in R`. Both point tests require $x\in A$.

* A **maximal** point of $T$ has no different $y\in A$ with $xTy$.
* A **maximum** of $T$ satisfies $yTx$ for every $y\in A$.

The theorem makes four assertions about supplied points. It applies to
empty and infinite carriers and asserts no existence.

1. [Distinct maximal points](src/common_maximal.miz#L73) of $T$ have
   opposite strict orders in $R$ and $S$. Either common edge would give
   its source a different successor. Each total order compares the two
   points, so they must choose opposite directions. Neither can contain
   the reverse of its chosen edge, since that would give a common edge.
2. [A maximum of either order](src/common_maximal.miz#L180) is maximal
   in $T$. Any common successor also lies below the maximum in that
   order. Antisymmetry forces equality.
3. [A point is a maximum of T](src/common_maximal.miz#L239) iff it is
   a maximum of both $R$ and $S$. For each $y\in A$, the incoming
   edge $yTx$ means exactly $yRx$ and $ySx$.
4. [Different maxima](src/common_maximal.miz#L294) of $R$ and $S$ are
   incomparable in $T$ by the first two arguments.

## Difference from #147 (JX10)

The saved `TotalOrderIntersection` at Base commit `493c46b` constructs
the intersection, characterizes incomparable pairs by strict reversal,
and tests totality by $R=S$. PP uses the same reasoning about opposite
directions after deriving incomparability from maximality. Its point
tests involve every potential successor or predecessor in the carrier.

For example, $0<1<2$ and $1<0<2$ reverse the pair $0,1$, yet both
points lie below the shared maximum $2$. The orders differ even though
their maxima agree. With $0<1<2$ and $2<1<0$, all three points are
maximal in the intersection. The middle point is neither input's
maximum, and the intersection has no maximum.

## Local comparison

The single locked, offline verification succeeded on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. The seven inputs were
the two Cargo manifests, lockfile, Foundation `lib.rs`, unchanged
`relations.miz` and `subset.miz`, and the new source. The 54 local
justifications each used at most six atoms by static count. The only
explicit witness is the supplied endpoint of a proposed edge.

A separate finite check covered all 15,018 ordered pairs of total
orders on labelled carriers of sizes zero through five. It checked
55,756 ordered pairs of distinct common maximal points and 11,978
cases of different input maxima. Independent audit and admission
remain pending.
