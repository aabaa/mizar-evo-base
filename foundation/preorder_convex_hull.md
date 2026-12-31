# The order-convex hull in a preorder

[PreorderConvexHull](src/preorder_convex_hull.miz#L36) is an original Base
result. Let $P\subseteq A\times A$ be reflexive on $A$ and transitive.
Write $x\le y$ for $(x,y)\in P$. For $U\subseteq A$, separate two sets
from $A$ using [generated_upper and generated_lower](src/preorder_convex_hull.miz#L14).

$$
\uparrow U=\{x\in A\mid \exists u\in U,\ u\le x\},\qquad
\downarrow U=\{x\in A\mid \exists v\in U,\ x\le v\}.
$$

Separation supplies each set and extensionality gives uniqueness.
Transitivity makes the first upward closed and the second downward
closed. Reflexivity puts $U$ in both by inclusion. Any upward closed
superset must contain every point above a member of $U$, and the dual
argument applies to the downward closed supersets.

The theorem uses Base's intersection directly. For any object $x$,

$$
x\in H=\uparrow U\cap\downarrow U
\quad\Longleftrightarrow\quad
x\in A\ \land\ \exists u,v\in U,\ u\le x\le v.
$$

The source writes two independent existential clauses. The witnesses
may coincide, so each $x\in U$ belongs to $H$ using $u=v=x$.

* **Convexity.** Suppose $a,b\in H$ and $a\le x\le b$ with $x\in A$.
  Use the lower witness of $a$ and the upper witness of $b$. From
  $u\le a\le x\le b\le v$, transitivity gives $u\le x\le v$.
* **Leastness.** If $U\subseteq C\subseteq A$ and $C$ is order-convex,
  both witnesses of any $x\in H$ belong to $C$. Convexity puts $x$ in
  $C$, proving $H\subseteq C$.

For empty $U$ both generated sets are empty, including when $A$ is empty.
For $U=\{a\}$ the hull consists of all $x$ with $a\le x\le a$. Distinct
mutually related points can therefore occur. No totality, antisymmetry,
or extrema are assumed.

## Local comparison

The static screen covered 345 saved comparisons in 102 series, including
21 terminal failures, plus local drafts and decisions outside the index.
The principal downset comparison, common-bound filters, closure extensions
and equivalence saturation have different obligations. The proof imports
only the merged relations and subset modules.

One isolated locked, offline comparison passed with the six-atom limit.
Base was at `966bd357269e7e20ad62211fa444f634ef034749` and the fixed
processor was `b909a5faba5cb31877c17e0d6f6359db3972eb55` according to
the saved binary provenance. Exit 0, JSON success, empty stderr.
All seven SHA-256 digests below matched before and after comparison.

```text
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
d93088a81916b1d365aa5ebf2e76c6da105f366d924a40c0ac7d16c8d1ce849f  foundation/src/preorder_convex_hull.miz
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
```

#474 remains on formal HOLD. All previous STOP and NO-RETEST decisions,
pins and signature remain unchanged. No formal admission is claimed.
