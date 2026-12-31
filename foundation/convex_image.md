# Order-convex sets under a monotone map

Let $h:(A,R)\to(B,S)$ be a monotone map between preorders. Its graph
$H\subseteq A\times B$ is total on $A$ and single-valued. The
[bounded definitions](src/convex_image.miz#L5) use the preorder and
convexity predicates from B113 and the graph, edge preservation and
image definitions from B122. They are local to this comparison.
Both proofs are original Base results.

**[ConvexPreimage](src/convex_image.miz#L78).** Let $V$ be order-convex
in $B$. For $a,b\in h^{-1}[V]$ and $a\le_R x\le_R b$ with $x\in A$,
totality gives $y=h(x)\in B$. Monotonicity gives
$h(a)\le_S y\le_S h(b)$. Both endpoints belong to $V$, so $y\in V$
and $x\in h^{-1}[V]$.

**[ConvexImageByLifting](src/convex_image.miz#L209).** Let $U$ be
order-convex in $A$. Assume the following [interval lifting
condition](src/convex_image.miz#L54) for every $a,b\in U$ and $y\in B$.

$$
h(a)\le_S y\le_S h(b)
\quad\Longrightarrow\quad
\exists x\in A\;\bigl(a\le_R x\le_R b\ \land\ h(x)=y\bigr).
$$

Given $u,v\in h[U]$ with $u\le_S y\le_S v$, choose $a,b\in U$ with
$h(a)=u$ and $h(b)=v$. The lift uses these same endpoints. Convexity
puts the resulting $x$ in $U$, so $y\in h[U]$. The proof needs no
prior comparison of $a$ and $b$. It uses the lift directly, without
deriving it from monotonicity.

**Why the extra hypothesis matters.** Map the two-element chain
$a<b$ into $0<1<2$ by $h(a)=0$ and $h(b)=2$. The whole source is
convex and the map is monotone. Its image misses $1$, precisely where
the lift fails. This example is explanatory. The source proves only
the two theorems above.

## Local comparison

The static screen covered 349 saved comparisons in 106 series, including
21 terminal failures. No matching proof or STOP was identified. In
particular, B113 constructs a hull in one preorder and B122 lifts a
single outgoing edge. Here one witness must satisfy both bounds.

One isolated locked, offline comparison passed on Base
`966bd357269e7e20ad62211fa444f634ef034749` with the fixed processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` per saved native provenance.
The six-atom guard was unchanged. Exit 0, JSON success, empty stderr.
All seven SHA-256 digests matched the frozen package before and after
comparison and the local source files.

```text
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
3674a64269a905cfa230a3bceee1d40a5c37c92fadcde4aea6fc6beb27cafad5  foundation/src/convex_image.miz
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
```

#474 remains on formal HOLD. All STOP/NO-RETEST decisions, pins and
signature remain unchanged. This comparison confers no formal admission.
