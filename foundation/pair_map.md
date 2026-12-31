# Pairing two maps on a common domain

[PairMapKernelIntersection](src/pair_map.miz#L128) is an original Base
result. The inputs are graphs of total, single-valued maps
$f:A\to B$ and $g:A\to C$. Neither component has to be injective or
surjective. There is no finiteness or nonemptiness assumption.

## M07 · The graph and its image

[Separate](src/pair_map.miz#L33) the following graph from $A\times(B\times C)$.

$$
H=\{(x,(b,c))\mid (x,b)\in F,\ (x,c)\in G\}.
$$

The [row proof](src/pair_map.miz#L226) decodes the outer pair and then
the output pair. Both input edges have their specified endpoints, so
the product bound discards no valid row. [Totality](src/pair_map.miz#L317)
uses both values at the same $x$. For [uniqueness](src/pair_map.miz#L379),
write any output as $(d,e)$. Single-valuedness gives $d=b$ and $e=c$.

Put $J=\operatorname{ran}H$. The [image law](src/pair_map.miz#L493) is

$$
(b,c)\in J \quad\Longleftrightarrow\quad
\exists z\in A\ (f(z)=b\land g(z)=c).
$$

Its [first projection](src/pair_map.miz#L559) is $\operatorname{dom}J=f[A]$.
A joint witness gives a first edge. Conversely, for $b=f(x)$, take
$c=g(x)$ at that same key. The [second projection](src/pair_map.miz#L678)
is $\operatorname{ran}J=g[A]$ by retaining the second edge and, conversely,
completing it with the first value at its key.

## M07 · Injectivity

The [kernels and diagonal](src/pair_map.miz#L71) are bounded by $A^2$.
A kernel pair has a common output witness in the indicated codomain.
Write $K=\ker f\cap\ker g$. Each $x\in A$ gives a [loop](src/pair_map.miz#L916)
in both kernels by totality. Hence $\Delta_A\subseteq K$.

* [If the pair map is injective](src/pair_map.miz#L995), take $(x,y)\in K$.
  The two common output witnesses $b,c$ give $(x,(b,c))$ and $(y,(b,c))$
  in $H$. Cancel their shared output to get $x=y$, so $K=\Delta_A$.
* [If $K=\Delta_A$](src/pair_map.miz#L1129), decompose any shared output
  as $(b,c)$. Its two coordinates witness both kernel memberships.
  Thus $(x,y)\in\Delta_A$ and $x=y$.

[Extensionality on a product](src/pair_map.miz#L803) checks arbitrary
members using the bounds of both sets. This rules out stray nonpairs.

## M08 · When is the image the full rectangle?

The [criterion](src/pair_map.miz#L1230) is

$$
J=f[A]\times g[A]\quad\Longleftrightarrow\quad
\forall x,y\in A\ \exists z\in A\ (f(z)=f(x)\land g(z)=g(y)).
$$

[Forward](src/pair_map.miz#L1233), the rectangle contains $(f(x),g(y))$.
The image law gives the common key $z$. [Backward](src/pair_map.miz#L1281),
the projections give inclusion in the rectangle. For the reverse
inclusion, choose witnesses for the two individual image memberships
and apply the condition to obtain a joint witness. This uses only
individual values. No set of fibers is constructed.

The two criteria are independent. Two identity maps on a two-point set
give an injective diagonal image missing the off-diagonal pairs. Two
constant maps on that domain fill their one-point rectangle but fail
injectivity. On a four-point square, the coordinate maps fill the
rectangle injectively although neither component is injective.

For [empty $A$](src/pair_map.miz#L1476), the product bound forces
$H=\varnothing$, so $J=\varnothing$ and the graph is injective. The
component images, both projections, kernels and diagonal are empty.
Mixing holds vacuously. If either target is empty, totality already
forces $A$ empty.

## Saved comparison

The sole frozen comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` used processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`, executable SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
The command `mizar verify --locked --offline --message-format json`
exited 0 with empty stderr. Raw stdout follows.

```json
{"command":"verify","error":null,"kind":"command_finished","schema_version":1,"success":true}
```

All seven input hashes and the binary digest matched before and after.
The six support files are byte-identical to those of B143 and M01.

```text
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
4539a74751f52875dc869b8204dabec5675c6b64fd3c8769793d6ce64f92a68c  foundation/src/pair_map.miz
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
```

The static screen covers 276 justifications. Five have a conservative
bound of six atoms. The processor emits no runtime atom trace. A separate
finite graph calculation checked all 87,324 pairs for domain sizes
0 through 5 and both target sizes 0 through 3. It checked mixing by
composing the two kernel relations and comparing with $A^2$. All four
combinations of injectivity and rectangle equality occurred.

This local comparison leaves formal admission pending.
