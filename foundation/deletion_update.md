# B141 · Deleting inputs and updating relations

[DeletionUpdate](src/deletion_update.miz#L72) is an original Base result
for arbitrary relations $R,S\subseteq A\times B$ and a set of keys $U$.
Write $R_x$ for the set of outputs of $R$ at $x$. Rows may be empty or
multivalued. The [product bounds](src/deletion_update.miz#L84) ensure
that testing for an output in $B$ detects every nonempty row.

The proof uses predicates on edges. The following operations are notation
for their membership conditions.

$$
\begin{aligned}
(x,y)\in D_U R &\iff x\notin U\land (x,y)\in R,\\
(x,y)\in R\mathbin{\triangleright} S
 &\iff (x,y)\in S\lor (x\notin\operatorname{dom} S\land (x,y)\in R).
\end{aligned}
$$

## Deletion

[Deleting from both inputs](src/deletion_update.miz#L176) always works.

$$
D_U(R\triangleright S)=D_U R\triangleright D_U S.
$$

The [witness argument](src/deletion_update.miz#L126) gives
$x\in\operatorname{dom}(D_U S)$ exactly when $x\in\operatorname{dom} S$
and $x\notin U$. Outside $U$ the same output witnesses membership
in both domains. Inside $U$ deletion removes every edge on both sides.

[Deleting from the left input alone](src/deletion_update.miz#L194)
has a sharp condition.

$$
D_U(R\triangleright S)=D_U R\triangleright S
\iff U\cap\operatorname{dom} S=\varnothing.
$$

An output of $S$ at a deleted key survives on the right and disappears
on the left. [Conversely](src/deletion_update.miz#L229), disjointness
protects every edge of $S$. The fallback edges of $R$ undergo the same
deletion on both sides.

## Commutation

[Reversing the priority](src/deletion_update.miz#L257) gives the same
relation exactly when $R_x=S_x$ for every
$x\in\operatorname{dom} R\cap\operatorname{dom} S$.
At a shared input the two orders select the two complete rows.
[Elsewhere](src/deletion_update.miz#L278) both select the only available
row or return no outputs. A single shared output does not suffice.
For example, rows $\{a,b\}$ and $\{b\}$ differ when $a\ne b$.

The [same criterion](src/deletion_update.miz#L306) holds for successive
updates of any starting relation $T$.

$$
(T\triangleright R)\triangleright S=(T\triangleright S)\triangleright R
\iff R\triangleright S=S\triangleright R.
$$

Only keys absent from both updates can retain an edge of $T$.
The proof reads $T$ only by edge membership and needs no bound on it.

## Isolated comparison

One locked, offline comparison returned exit 0 and empty stderr. The
sole root imported exactly the two import-free modules `relations` and
`subset`. All six support files matched the accepted B138 comparison
and Base `966bd357269e7e20ad62211fa444f634ef034749`. All seven inputs
and the fixed executable were unchanged after verification.

The recorded processor revision is `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
The six-atom review was static. At line 122 the two graph bounds, two
edges and two input predicates exhaust the limit. Line 349 combines
six distinct propositions. The processor supplied no runtime atom trace.
This comparison leaves formal admission on hold.

Raw stdout was 94 bytes including its final newline.

```json
{"command":"verify","error":null,"kind":"command_finished","schema_version":1,"success":true}
```

### SHA-256

```text
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
aca8cf1f2266916356f572752b97e20f6f5e714444f0cc07ae42cb14413e3e53  foundation/src/deletion_update.miz
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d  cargo-mizar-fixed
afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7  verify.stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  verify.stderr
```
