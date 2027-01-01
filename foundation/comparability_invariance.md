# OC1 · Chains and antichains under changes of direction

[ComparabilityInvariance](src/comparability_invariance.miz#L86) is an
original Base result. Let $R,S$ be partial orders on the same set $A$.
For every **distinct** $x,y\in A$, assume exactly

$$
(xRy\lor yRx)\iff(xSy\lor ySx).
$$

For every supplied $C\subseteq U\subseteq A$, the two orders agree on
whether $C$ is a chain, an antichain, an inclusion-maximal chain in $U$,
or an inclusion-maximal antichain in $U$. They also agree on each proposed
one-point addition in $U$. No maximal subset is constructed.

## The point test

For $x\in U$, inspect each $y\in C$ different from $x$.

| Property of $C$ | What prevents adjoining $x$ when $C$ has the property |
| --- | --- |
| Chain | Some such $y$ is incomparable with $x$. |
| Antichain | Some such $y$ is comparable with $x$. |

[The same witness](src/comparability_invariance.miz#L108) works in either
order. Testing every $x\in C$ gives the two [subset equivalences](src/comparability_invariance.miz#L220).
For [an addition](src/comparability_invariance.miz#L251), the old pairs
must pass and the new point must have no obstruction. This exhausts the
distinct pairs of $C\cup\{x\}$ because comparability is symmetric.
The test also works when $x\in C$.

## Inclusion in the supplied universe

[Both maximality predicates](src/comparability_invariance.miz#L76) first
require $C\subseteq U$ and the property of $C$. For every
$C\subseteq D\subseteq U$ and $x\in U$, if $D\cup\{x\}$ passes,
they require $D\subseteq C$ and $x\in C$.

* Inclusion maximality implies this condition since the tested extension
  contains $C$ and lies in $U$.
* Any proper superset $D$ with the property has a point $x\in D\setminus C$.
  Marking that point tests $D$ itself and violates the condition.
  Equivalently, taking $D=C$ in the test detects the single addition
  of that point, since both properties pass to subsets.

[The proof](src/comparability_invariance.miz#L287) transfers each test
with $D,x$ fixed. If $U$ is empty, the empty subset is maximal for both
properties. If $U$ is inhabited, any singleton extends the empty subset.
There is no finiteness or choice hypothesis.

For example, take the orders $0<1<2$ and $0<2<1$. They agree on all
comparabilities, keep the direction on $0,1$, and reverse it on $1,2$.
The whole set remains a maximal chain and the singletons remain maximal
antichains. The maximal element changes from $2$ to $1$.

## Prior statements and verification

* [#146, Y14](https://github.com/aabaa/mizar-evo-base/pull/146) tests
  $P=\{(x,y),(y,x)\}$ against arbitrary relations. Agreement on whether
  $P$ meets each relation is exactly the disjunction equivalence above.
  OC1 uses this condition only on distinct carrier points. Antisymmetry
  precludes full occupancy there. No relative orientation test is assumed.
* [#140, W32](https://github.com/aabaa/mizar-evo-base/pull/140) starts
  with an antichain in one order on $A$. It tests $x\in A\setminus C$
  and characterizes maximality by coverage of all of $A$ by comparable
  witnesses. OC1 transfers both properties between orders for arbitrary
  supplied subsets, with maximality relative to $U$. W25 in that PR
  concerns principal common bounds.
* The prior statements screened include restriction of connectedness,
  images of chains under monotone maps, extensions above a chain in a
  directed union, and cofinal antichains of maximal elements. None gives
  these two-order equivalences.

The sole `mizar verify --locked --offline --message-format json` comparison
on Base `966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned JSON success, exit 0
and empty stderr. The two manifests, lockfile, Foundation `lib.rs`,
`relations.miz`, `subset.miz` and the new module retained their hashes.
All 76 local justifications counted at most six atoms in the static check.

A separate enumeration on labelled carriers of sizes zero through five
checked 44,654 ordered pairs of partial orders satisfying the hypothesis,
covering 10,621,444 choices of the orders and nested subsets. It compared
the marked tests with direct proper-superset checks. Independent audit
and formal admission remain pending.
