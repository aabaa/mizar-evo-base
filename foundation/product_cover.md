# Covers and extremal points of a product order

These two original Base results use supplied partial orders $R$ on $A$
and $S$ on $B$. The [product hypothesis](src/product_cover.miz#L25)
bounds the supplied graph $P$ by $(A\times B)^2$ and requires, for
points of the product,

$$
(a,u)\le_P(b,v) \iff a\le_R b \land u\le_S v.
$$

The proof imports only `.relations` and `.subset`. It uses the original
ordered pair, Cartesian product and subset definitions. The new predicates
describe the inputs and their properties. No order graph is constructed.

## M14 · [ProductCover](src/product_cover.miz#L81)

Write $x\lessdot y$ when $x<y$ and every point between them, inclusively,
equals $x$ or $y$. For $a,b\in A$ and $u,v\in B$,

$$
(a,u)\lessdot_P(b,v)
\iff (a\lessdot_R b \land u=v) \lor (a=b \land u\lessdot_S v).
$$

[Strictness](src/product_cover.miz#L163) requires at least one coordinate
to change. If both increase strictly, [take $z=(b,u)$](src/product_cover.miz#L208).
It belongs to $A\times B$. Reflexivity at $u$ gives $(a,u)<_P z$ and
reflexivity at $b$ gives $z<_P(b,v)$. Pair injectivity gives the two
inequalities of points. This [rules out a cover](src/product_cover.miz#L290).

With one coordinate fixed, any intermediate point of the moving factor
[lifts](src/product_cover.miz#L310) to a product point. It must lift to
an endpoint, so the moving coordinate takes a cover step. Conversely,
[decode any intermediate product member](src/product_cover.miz#L453)
as $(c,w)$. If $u=v$, then $u\le_S w\le_S u$ forces $w=u$ by
antisymmetry. The first cover forces $c=a$ or $c=b$. The other case
uses antisymmetry in $R$ and the cover in $S$.

## M15 · [ProductExtrema](src/product_cover.miz#L550)

[Nonemptiness](src/product_cover.miz#L573) of $A\times B$ is equivalent
to nonemptiness of both factors. Given $a\in A$ and $u\in B$,

* [$(a,u)$ is minimal](src/product_cover.miz#L702) iff $a$ and $u$ are both minimal in their respective orders.
* [$(a,u)$ is maximal](src/product_cover.miz#L864) iff $a$ and $u$ are both maximal in their respective orders.

A strict predecessor in either factor lifts by keeping the other
coordinate fixed. Conversely, a strict product predecessor has at least
one strictly smaller coordinate. Reversing the comparisons gives the
successor argument. The fixed coordinates come from the given point.
If either factor is empty, there is no product point and no conclusion
about extremal points of the other factor follows from the pointwise laws.

Minimal means having no strict predecessor. A least point must be below
every point. Dually, maximal excludes strict successors and greatest
requires being above every point. For example, the product of a two-point
antichain and a singleton has two minimal and two maximal points. It has
neither a least nor a greatest point. Even nonempty factors need not have
extremal points, as the usual order on the integers illustrates.

## Local comparison and audit

One locked, offline comparison of the two theorems in one file passed on
Base `966bd357269e7e20ad62211fa444f634ef034749` using processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. The executable SHA-256 was
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
The exit code was 0 and stderr was empty. Raw stdout follows.

```json
{"command":"verify","error":null,"kind":"command_finished","schema_version":1,"success":true}
```

All seven frozen inputs matched before and after the run.

```text
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
c011223e9ae224ce460fd0a786973013784476e9dcac7f1fd51680e6370824a8  foundation/src/product_cover.miz
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
```

The saved evidence audit checked the original archive, its 25 checksums,
the Git originals and the recorded outcome without rerunning the proof.
The static review accounted for 193 justifications. Eight reached the
six-atom bound. These are source estimates. No runtime atom trace was
recorded.

A separate finite calculation enumerated every labelled partial order on
zero through four points. Across 59,049 ordered pairs of factors it found
485 empty products, 883,600 product points, 582,800 covers in each
direction and 688,900 strict two-coordinate moves. Removing all strict
edges admitting a two-step strict path gave exactly the predicted covers.
Sources and sinks gave exactly the predicted extremal points. These
checks supplement the proof. Formal admission remains pending.
