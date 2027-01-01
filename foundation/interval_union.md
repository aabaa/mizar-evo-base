# CV2 · Union of closed intervals in a total order

[IntervalUnion](src/interval_union.miz#L80) is an original Base result.
Let $a\le b$ and $c\le d$ in a total order on $A$. Supply
$p=\min(a,c)$ and $q=\max(b,d)$. If the intervals share a point, then

$$
s\in [p,q] \iff s\in [a,b]\ \lor\ s\in [c,d].
$$

This holds for every object $s$, with carrier membership included in
each interval test. The same conclusion holds if $b<c$ with no point
of $A$ strictly between them, or if $d<a$ with the corresponding
no-intermediate condition. These are the two explicit cover alternatives.
For example, in the chain $0<1<2$, the singletons at 0 and 1 qualify.
The singletons at 0 and 2 miss 1, so disjointness alone cannot suffice.

## Proof

The minimum and maximum give independent tests

$$
p\le s \iff a\le s\ \lor\ c\le s,
\qquad
s\le q \iff s\le b\ \lor\ s\le d.
$$

They put either input interval inside the outer one. For the converse,
a common point gives $c\le b$ and $a\le d$ by transitivity. If $b$
is covered by $c$, then $a\le b<c\le d$ supplies the second comparison.
The opposite cover supplies the first.

For $s\in A$, each pair $(u,v)=(b,c),(d,a)$ therefore satisfies
$s\le u$ or $v\le s$. When $v\le u$, compare $s$ with $v$ and use
transitivity. In the cover case, failure of both tests gives $u<s<v$,
contradicting the cover. These two disjunctions rule out both ways that
the outer tests could hold while neither input contains $s$.

The proof never orders the lower endpoints relative to each other in
advance. It allows nesting in either direction, identical intervals,
singletons and a shared endpoint. It constructs no set or extremum.

## Scope and prior results

The local Base screen found no equivalent obligation. B113 gives the
least convex hull of a subset and B114 treats convexity under maps.
B142 and B144 use the inner bounds for intersection and clipping.
M13 concerns products, M16 concerns covers under restriction, W26
compares internal and global bounds, and JX08 tests enclosure and
endpoint uniqueness. None establishes the two-interval union law.

The standalone source retains B144's seven order and interval predicates
and M16's four strict comparison and cover predicates verbatim. Only
the existing relations and subset modules are imported. No earlier proof
is an input.

## Saved comparison

The sole native locked, offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` passed with exit 0, JSON
success and empty stderr. The fixed processor is
`b909a5faba5cb31877c17e0d6f6359db3972eb55` by saved binary provenance.
All seven input hashes and the tool hashes matched before and after.
The six-atom limit remained in force. The static review of 71 proof
steps gives estimates only. The command returned no runtime atom counts.

Supplementary enumeration checked 18,382 ordered pairs of intervals
on chains through size 12, including 2,002 adjacent disjoint pairs and
4,004 gapped pairs. The saved CV2 archive contains the input tree, scope
screen, scripts, manifests and raw comparison output. Independent audit
and formal admission remain pending.
