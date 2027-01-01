# W25 · Principal sets of common bounds

Let $R$ be a partial order on $A$ and take $a,b\in A$. Write $x\le y$
when `ordered_pair(x,y) in R`. The two original Base results are

* [PrincipalCommonUpperBounds](src/principal_common_bounds.miz#L82).
  The common upper bounds of $a,b$ form a principal up-set iff their
  join exists. The unique generator is the join.
* [PrincipalCommonLowerBounds](src/principal_common_bounds.miz#L305).
  The common lower bounds form a principal down-set iff the meet exists.
  The unique generator is the meet.

## Membership and witnesses

The [order, join and meet predicates](src/principal_common_bounds.miz#L6)
match the original B142 definitions. Their arguments start with the
carrier and the relation. For a join or meet, the two points come next
and the candidate comes last. Base `966bd357` supplies
[ordered pairs and products](src/relations.miz) and [inclusion](src/subset.miz).
The order is contained in $A\times A$.

The [generator predicates](src/principal_common_bounds.miz#L35) require
$p\in A$ and compare membership at every object $x$. The respective
tests are

$$
\begin{aligned}
(x\in A\land a\le x\land b\le x)&\iff(x\in A\land p\le x),\\
(x\in A\land x\le a\land x\le b)&\iff(x\in A\land x\le p).
\end{aligned}
$$

In the [upper test](src/principal_common_bounds.miz#L100), setting $x=p$
and using reflexivity gives $a\le p$ and $b\le p$. At an arbitrary
common upper bound $x$, the same test gives $p\le x$. Conversely, a
join satisfies the forward implication by leastness. Transitivity
along $a\le p\le x$ and $b\le p\le x$ gives the reverse implication.
The [lower test](src/principal_common_bounds.miz#L323) uses $x\le p$
and the chains $x\le p\le a$ and $x\le p\le b$.

Each existence proof takes the same $p$ in both directions. Testing
each generator at the other gives both comparisons, so antisymmetry
forces equality. No comparability or distinctness of $a,b$ is required.
For example, two incomparable points in a two-element antichain have
no common upper or lower bound. The empty set is never principal, since
every generator belongs to its own principal set.

## Local comparison

One locked, offline comparison with the fixed six-atom processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` exited 0 with JSON success
and empty stderr. The compared module and six unchanged Base files
retained their SHA-256 digests. The module digest is
`ebe331d68908522fe7711c6bbb5bbb2fd2f6229943f4809f85a5abe95ca531f1`.
Formal admission remains pending.
