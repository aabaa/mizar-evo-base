# Intervals in a product order

[ProductOrderIntervals](src/product_order_intervals.miz#L45) is an original
Base result. Let $R$ and $S$ be partial orders on $A$ and $B$. The
[supplied relation](src/product_order_intervals.miz#L22) $P$ is contained
in $(A\times B)^2$ and compares pairs coordinatewise. Take $a,b\in A$
and $u,v\in B$. Put $p=(a,u)$, $q=(b,v)$, $I=[a,b]_R$, $J=[u,v]_S$
and $K=[p,q]_P$. Then

$$
K=I\times J,\qquad
K=\varnothing \iff I=\varnothing \lor J=\varnothing,
$$

$$
K\ne\varnothing \iff p\le_P q \iff a\le_R b \land u\le_S v.
$$

The bound on $P$ excludes stray edges. The coordinate rule is stated for
arbitrary objects. Outside the two carriers the bounds on $R$ and $S$
make the corresponding right-hand side false. No endpoint comparison,
totality or separate partial-order premise on $P$ is required.

## Proof

1. [Separate each interval](src/product_order_intervals.miz#L28) from its
   carrier. For a [pair](src/product_order_intervals.miz#L100), split the
   lower and upper comparisons and regroup by coordinate. Conversely the
   two factor memberships give carrier membership and both comparisons.
2. [Check arbitrary objects](src/product_order_intervals.miz#L215).
   A member of $K$ can be decoded in $A\times B$. A member of the rectangle
   can be decoded in $I\times J$. In either direction substitute the
   decoded pair in the pair equivalence. Extensionality gives the equality.
3. [Test emptiness](src/product_order_intervals.miz#L293) by absence of
   members. A point in a rectangle supplies both coordinates, and
   [pairing two witnesses](src/product_order_intervals.miz#L373) gives a
   point in the rectangle. The predicate `empty_factor` is the disjunction
   of the two equalities with the empty set.
4. [Test one side](src/product_order_intervals.miz#L411). A member between
   the endpoints gives their comparison by transitivity. Conversely take
   the lower endpoint, using reflexivity. Apply this twice and use the
   [endpoint instance](src/product_order_intervals.miz#L66) of the product law.

If one coordinate is reversed or incomparable, the interval is empty.
For example, in two copies of the chain $0<1$, the interval from $(0,1)$
to $(1,0)$ is empty despite the strict increase in the first coordinate.
This distinguishes the result from B143's lexicographic order. B142 uses
a join and meet for an intersection. M07/M08 concern two maps evaluated
at a common key. Here the two interval witnesses are independent.

## Saved local comparison

The one locked, offline comparison used Base
`966bd357269e7e20ad62211fa444f634ef034749`, processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` and executable SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
The command `mizar verify --locked --offline --message-format json`
exited 0 with empty stderr. Its stdout was

```json
{"command":"verify","error":null,"kind":"command_finished","schema_version":1,"success":true}
```

The binary and all seven inputs were unchanged. The six common files
match the original B142, B143 and M07 packages and Base HEAD.

```text
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
0cbc8c2f3ce4a27a869a0944807bd3d759a3db36bc86c37c90eb721618550e6d  foundation/src/product_order_intervals.miz
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
```

The static screen covered 97 justifications. Eight reach the six-atom
limit at lines 138, 142, 146, 189, 197, 205, 494 and 540. The comparator
emitted no runtime atom trace. A supplementary calculation enumerated
all labeled partial orders on one through three points per side and all
33,856 endpoint cases. It found 10,404 nonempty and 23,452 empty intervals.

The M13 evidence archive preserves the exact comparison input, original
output, static review and checksums. Independent audit and formal admission
remain pending.
