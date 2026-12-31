# Two-sided interval clipping

[IntervalClipping](src/interval_clipping.miz#L130) is an original Base
result for a supplied total order $(A,\le)$ and endpoints $a\le b$ in
$A$. The notation $C_{ab}(x)=y$ below abbreviates the value predicate
[clamp](src/interval_clipping.miz#L33). No graph or family of maps is
constructed.

$$
C_{ab}(x)=
\begin{cases}
a & x<a,\\
x & a\le x\le b,\\
b & b<x.
\end{cases}
$$

Totality on $A$ makes the negated comparisons in the two outside
branches strict inequalities. The middle branch includes both endpoints,
even when $a=b$.

## Existence, uniqueness and monotonicity

[Basic](src/interval_clipping.miz#L404) supplies the witnesses $a,x,b$
in their respective cases. For any output $y$, [Read](src/interval_clipping.miz#L172)
proves the following test for every threshold $t$.

$$
t\le y \iff t\le b\ \land\ (t\le a\ \lor\ t\le x).
$$

In the low branch, $t\le x$ implies $t\le a$. In the middle,
$t\le a$ implies $t\le x$ and $t\le x$ implies $t\le b$. In the high
branch, $t\le b$ implies $t\le x$.

For $x\le u$, the test at $t=y$ passes for $x$ by reflexivity and
therefore passes for $u$. Thus $y\le C_{ab}(u)$. For equal inputs this
works in both directions, so antisymmetry gives uniqueness. The tests
at $a$ and $y$ give $a\le y\le b$. Together with the middle branch,
this shows $C_{ab}(x)=x$ exactly on $[a,b]$.

## Overlap and separation

For a second valid interval $[c,d]$, [Choices](src/interval_clipping.miz#L540)
constructs the extrema used in [Intersection](src/interval_clipping.miz#L839).
Put $p=\max(a,c)$ and $q=\min(b,d)$. The proof identifies membership in
both intervals with membership in $[p,q]$, and proves that they overlap
iff $p\le q$. In that case $p$ witnesses overlap.

[Combine](src/interval_clipping.miz#L679) applies the test twice. Put
$y=C_{ab}(x)$ and $z=C_{cd}(y)$. If $t\le z$, then $t\le d$ and either
$t\le c\le q$ or $t\le y\le b$. Hence $t\le q$ in either case.
Under $t\le q$ both upper tests pass, leaving

$$
t\le z \iff t\le c\ \lor\ t\le a\ \lor\ t\le x
        \iff t\le p\ \lor\ t\le x.
$$

These are exactly the tests for clipping to $[p,q]$. Applying the same
argument with the intervals swapped and using uniqueness proves

$$
C_{cd}(C_{ab}(x))=C_{pq}(x)=C_{ab}(C_{cd}(x)).
$$

This includes touching intervals, where both orders give their shared
endpoint. [Gaps](src/interval_clipping.miz#L876) proves disjointness iff
$b<c$ or $d<a$. [Separate](src/interval_clipping.miz#L1233) orients
the gap as $b<c$. The first composition then gives $c$ and the reverse
gives $b$, which are distinct. Interchanging the intervals covers $d<a$.

## B144 comparison record

The sole locked, offline comparison returned exit 0, JSON success and
empty stderr. The seven frozen input hashes and binary digest were
unchanged. The support files match B114, B142 and Base
`966bd357269e7e20ad62211fa444f634ef034749`. The processor is identified
by the saved records and fixed binary digest for
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. The six-atom review is
static. Command success provides no per-step runtime trace or formal
admission. Prior stops and holds remain in force.

Proof SHA-256
`b72485712eae7eccbf5212428f90828dc12f0875e0476a3c7c94ff62424456c9`.
