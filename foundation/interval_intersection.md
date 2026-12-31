# Intersection of two closed intervals

[IntervalIntersection](src/interval_intersection.miz#L61) is an original Base
result. Let $(A,\le)$ be a partial order and let $a,b,c,d\in A$. Assume
$p=a\vee c$ and $q=b\wedge d$ exist. These are the only two bounds
required. Write $I=[a,b]\cap[c,d]$, with both intervals taken in $A$.

**[Membership](src/interval_intersection.miz#L95).** For every $x\in A$,

$$
x\in I \iff p\le x\le q.
$$

A member is an upper bound of $a,c$ and a lower bound of $b,d$. Leastness
of $p$ gives $p\le x$, and greatestness of $q$ gives $x\le q$. Conversely,
the two chains $a\le p\le x\le q\le b$ and $c\le p\le x\le q\le d$
put $x$ in both intervals.

**[Nonemptiness](src/interval_intersection.miz#L239).** A member gives
$p\le q$ by transitivity. If $p\le q$, reflexivity puts both $p$ and $q$
in $I$. In particular, $p$ witnesses $I\ne\varnothing$.

**[Singleton](src/interval_intersection.miz#L272).** If $I$ is a singleton,
it is nonempty, so both endpoints belong to it and $p=q$. Conversely,
if $p=q$, then $p\in I$, and every $x\in I$ satisfies $p\le x\le p$.
Antisymmetry gives $x=p$, hence $I=\{p\}$.

No endpoint comparison is assumed. If $a\not\le b$ or $c\not\le d$,
then $p\le q$ would imply both comparisons by transitivity. The
intersection is therefore empty for reversed or incomparable endpoints.

## B142 comparison record

The single locked, offline comparison passed on Base
`966bd357269e7e20ad62211fa444f634ef034749` with fixed processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` and the six-atom limit.
The isolated package used B114's six unchanged support files and this
proof as its sole root. Both imports are used. All seven file hashes
matched before and after verification. The command returned exit 0,
JSON success and empty stderr. The saved result is command-level
evidence. Formal admission remains on hold.

Proof SHA-256
`bd22c01dde05d029fbbfa8dce2201cc908ad0adfc0464d8c313c6d7c61c6e71d`.
