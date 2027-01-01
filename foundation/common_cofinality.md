# CF1 and CF2 · Common upper witnesses in a cofinal antichain

[CommonCofinality](src/common_cofinality.miz#L87) is an original Base
result for partial orders $R,S$ on $A$ and supplied sets
$C\subseteq U\subseteq A$. Assume $C$ is an $R$-antichain and, for
distinct $x,y\in A$,

$$
(xRy\lor yRx)\iff(xSy\lor ySx).
$$

This makes $C$ an $S$-antichain too. A strict comparison $x<_R y$
means $xRy$ and $x\ne y$, and likewise for $S$.

## CF1 · Both supplied witnesses work

For $u\in U$, suppose $r,s\in C$ satisfy $uRr$ and $uSs$.
Then $uSr$ and $uRs$. If $u\in C$, antichainness forces $r=s=u$.

To see why $uSr$ holds, first dispose of $u=r$ by reflexivity.
Otherwise $u,r$ are comparable in $S$. The reverse direction would give
$rSuSs$, hence $rSs$. As both endpoints belong to $C$, they coincide,
so $uSs$ gives $uSr$ even in that case. Antisymmetry then gives $r=u$,
ruling out strict reversal. Interchanging the orders proves $uRs$.
The [proof](src/common_cofinality.miz#L218) uses the return edge
directly, including when the two supplied witnesses coincide.

Consequently a common upper witness in $C$ exists iff each order has an
upper witness in $C$. From separate witnesses one can reuse $r$. Conversely, any common
witness satisfies each separate requirement. Outside
$C$ the witnesses can differ. For example, take identical orders on
three points with $u$ strictly below two incomparable points $r,s$ and
take $C=\{r,s\}$.

## CF2 · Cofinality and maximal points

[Quantifying CF1 over $U$](src/common_cofinality.miz#L381) gives

$$
(\forall u\in U\;\exists c\in C\; (uRc\land uSc))
\iff
(\forall u\in U\;\exists r\in C\;uRr)\land
(\forall u\in U\;\exists s\in C\;uSs).
$$

Under this condition each of the following point tests is equivalent
to $x\in C$.

* $x\in U$ and no $y\in U$ satisfies $x<_R y$.
* $x\in U$ and no $y\in U$ satisfies $x<_S y$.
* $x\in U$ and no single $y\in U$ satisfies both strict comparisons.

For $x\in C$ and $xRy$ with $y\in U$, take $z\in C$ with $yRz$.
Transitivity and antichainness give $x=z$, so antisymmetry gives $x=y$.
The same reasoning applies to $S$. Either maximality prevents any strict
common upper point. Conversely a common maximal point must equal its
common cofinal witness. [Each outsider in $U$](src/common_cofinality.miz#L476)
has a distinct common upper witness in $C$.

When $U$ is empty, $C$ is empty, all cofinality tests hold vacuously,
and all three maximality predicates are false at every object. If $C$
is empty and $U$ is inhabited, all three cofinality tests fail. Equality with the
maximal points alone does not imply cofinality, as identical natural
number orders with $C=\varnothing$ show.

Both hypotheses matter. Without antichainness, take opposite total
orders on three points, $u$ the middle point and $C$ the two endpoints.
With all three points in $U$, each order is covered but neither endpoint
dominates $u$ in both.
Without comparability agreement, let the only strict pairs be $u<_R r$
and $u<_S s$ on three distinct points. With the same $U,C$, the endpoints
form an antichain in both orders and again fail to cover $u$ jointly.

## Provenance and scope

The [owner request](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8281860098)
specifies two unmerged comparisons. The public diffs matched the supplied
patches, and their sources matched the archived seven-input comparisons.

* [#180 OC1, ComparabilityInvariance](https://github.com/aabaa/mizar-evo-base/blob/ef37a8ae00cf2fa4ce99b300960139f89925e5f9/foundation/src/comparability_invariance.miz#L86)
  at `ef37a8ae00cf2fa4ce99b300960139f89925e5f9` supplies the distinct-pair
  test. The local antichain clause says that any two comparable members
  are equal, exactly the absence of a distinct comparable peer.
  Source SHA-256 `b98c75cab9b5e6a49592d41dc5a87eb8f55b21a839554c47657f0434cceaee62`.
  Saved archive SHA-256 `2617e4057eb5b35aa0f902b94dac9164242a022028fed39900f5c1bd89b5b5c6`.
* [#171 AF2, CofinalAntichain](https://github.com/aabaa/mizar-evo-base/blob/0fd6653a0a310caed37c0e86c713b90012c6b3d5/foundation/src/cofinal_antichain.miz#L55)
  at `0fd6653a0a310caed37c0e86c713b90012c6b3d5` supplies the conditional
  maximal-point criterion. Reflexivity makes weak coverage equivalent
  to membership or a strictly higher witness. The proof derives the
  guarded implication locally for each order.
  Source SHA-256 `cc75d4f06d43d4f2bf12d2d300d5568800109e88e1d3bd1cc04454fbdfe4b412`.
  Saved archive SHA-256 `ee4873d3bbccf207ac557c68f2a7324176260db873bc16860b7d989bb0af8fca`.

The duplicate screen covered 816 statement variants and saved dispositions.
OC1, W32 and IO address inclusion maximality or comparable coverage. AF2
uses one order. PP concerns total orders with a supplied intersection.
No matching synchronization result was found in that inventory. The
proof imports only `.relations` and `.subset`. It constructs no set or
relation and asserts no general existence. IO is independent. OR1, MX1
and all earlier STOP, HOLD and NO-RETEST dispositions remain closed.

## Limited comparison

The first and only locked, offline comparison used Base
`966bd357269e7e20ad62211fa444f634ef034749` and processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. It returned JSON success,
exit 0 and empty stderr. All seven input digests stayed unchanged.
The static count over 119 justifications reached six atoms, counting
unopened quantified formulas as single atoms. Enumeration on labelled
carriers of sizes zero through five checked 44,654 qualifying ordered
pairs and 5,747,132 choices including the nested antichain and universe.
Independent audit and formal admission remain pending.
