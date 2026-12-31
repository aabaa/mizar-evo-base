# All targets with a prescribed inverse image

[PreimageAllSolutions](src/preimage_all_solutions.miz#L50) is an original
Base theorem for a total function $f:A\to B$ supplied as a bounded graph.
For $U\subseteq A$ and every $V\subseteq B$ it gives

$$
f^{-1}[V]=U
\quad\Longleftrightarrow\quad
f[U]\subseteq V\subseteq B\setminus f[A\setminus U].
$$

When $U$ contains the whole fiber of each of its points, the two bounds
are the [least and greatest solutions](src/preimage_all_solutions.miz#L468).
Otherwise a fiber meets both $U$ and its complement. Its output would
have to lie both inside and outside $V$, so there is no solution.
No surjectivity assumption is needed. Every unused output is optional,
including when $A$ is empty.

## What the stronger statement adds

B110 already characterizes exact solutions by saturation and agreement
on $f[A]$. Its description also implies the exact interval above.
The [new assertion](src/preimage_all_solutions.miz#L157) allows independent
source bounds $U,H\subseteq A$ and determines all targets at once.

$$
U\subseteq f^{-1}[V]\subseteq H
\quad\Longleftrightarrow\quad
f[U]\subseteq V\subseteq B\setminus f[A\setminus H].
$$

For example, let $f(a)=f(b)=p$, $f(c)=f(d)=q$ and $B=\{p,q,r\}$,
with $A=\{a,b,c,d\}$. Take $U=\{a\}$ and $H=\{a,b,c\}$.
Neither source bound is an inverse image. Yet $\{p\}$ and $\{p,r\}$
are precisely the targets meeting the two constraints. Both have
inverse image $\{a,b\}$. This example also illustrates the two
endpoints for the exact problem with source $\{a,b\}$.

## Construction and proof

The only imports are [relations](src/relations.miz) and [subset](src/subset.miz).
The local graph, saturation, image and inverse image definitions follow
B110's membership conditions. No previous proof module enters the package.
All new set descriptions use separation inside a supplied set.

* The [upper target](src/preimage_all_solutions.miz#L84) contains precisely
  those $y\in B$ for which every $x\in A$ over $y$ belongs to $H$.
  A counterexample is exactly a witness to $y\in f[A\setminus H]$.
* If the inverse image covers $U$, single-valuedness puts every output
  of $U$ in $V$. If it lies inside $H$, every selected fiber lies in $H$.
  Conversely totality gives each point of $U$ an output, which the lower
  bound puts in $V$. The upper bound puts every point over $V$ in $H$.
* [Set $H=U$](src/preimage_all_solutions.miz#L405) and use extensionality.
  The [bounds are ordered](src/preimage_all_solutions.miz#L313) exactly
  when every fiber meeting $U$ lies in $U$. If ordered, each bound
  satisfies the interval test by reflexivity. Any solution implies
  that the bounds are ordered by transitivity.

## Local comparison record

The static screen covered 349 saved comparisons in 106 series, including
21 terminal failures, plus saved notes on earlier stops. No equivalent
two-bound assertion or specific common failure was identified. The
older unlocated diagnostics do not determine a cause. The separate
finite check covered 499 maps on carriers of sizes zero through four
and 1,318,855 choices of map, source bounds and target.

One isolated comparison ran with the fixed executable using
`mizar verify --locked --offline --message-format json`. Exit 0,
JSON success, empty stderr. The pinned source shows the six-atom guard.
No runtime atom trace was collected.

| Identity | Value |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

All seven SHA-256 digests matched before and after comparison.

```text
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
3f01c780a69838ccdaa648b57ef20b3380635b05216abe6a1c6bd6d275ab61ef  foundation/src/preimage_all_solutions.miz
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
```

Comparison only. Formal #474 remains on HOLD. All earlier STOP/NO-RETEST
decisions, pins and signature remain unchanged.
