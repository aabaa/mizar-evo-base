# B86 · How the two arguments of a relational residual vary

Fix $R,S\subseteq A\times B$ and $T,U\subseteq A\times C$. Write $aRb$
for $(a,b)\in R$. A [bounded residual](src/residual_monotonicity.miz#L8)
$Q(R,T)\subseteq B\times C$ satisfies

$$
(b,c)\in Q(R,T)\iff b\in B\land c\in C\land
\forall a\,(aRb\Rightarrow aTc).
$$

The output product stays fixed throughout. For example, an empty
incoming column allows every $c\in C$. Replacing $B$ by the range of
each first argument would lose those columns. The explicit product
bound also rules out nonpair members that the pair test cannot see.

## Supplied relations

[ResidualMonotonicity](src/residual_monotonicity.miz#L28) first bounds
$R\cup S$ in $A\times B$ and $T\cap U$ in $A\times C$. Given
$Q=Q(R,T)$, its two branches take $P=Q(S,T)$ and $H=Q(R,U)$
independently.

| First argument | Second argument |
| --- | --- |
| $Q(R\cup S,T)=Q\cap P$ | $Q(R,T\cap U)=Q\cap H$ |
| $R\subseteq S\Rightarrow P\subseteq Q$ | $T\subseteq U\Rightarrow Q\subseteq H$ |

For the [union](src/residual_monotonicity.miz#L207), each incoming edge
belongs to $R$ or $S$. Requiring the implication for either origin is
equivalent to requiring both original column tests. For the
[intersection](src/residual_monotonicity.miz#L272), each incoming
$R$-edge must give an edge in both $T$ and $U$. Thus the tests again
combine by conjunction. With the common carrier guards, the
[first intersection](src/residual_monotonicity.miz#L426) and
[second intersection](src/residual_monotonicity.miz#L512) themselves
witness the two combined residual laws.

The [order argument](src/residual_monotonicity.miz#L80) starts with
any member of $Q(D,E)$ and decomposes it as $(b,c)$ by its product
bound. If $F\subseteq D$ and $E\subseteq G$, then
$aFb\Rightarrow aDb\Rightarrow aEc\Rightarrow aGc$.
Hence $Q(D,E)\subseteq Q(F,G)$. Holding one input fixed gives each
variance. Applying the argument twice with equal inputs gives
[uniqueness](src/residual_monotonicity.miz#L167) by extensionality.
In particular every supplied solution of either combined law equals
the corresponding intersection.

## Constructing the starting relations

[ResidualInputs](src/residual_monotonicity.miz#L546) constructs $Q,P,H$
simultaneously from the four inputs alone. The local
[column filter](src/residual_monotonicity.miz#L541) separates $B\times C$
by the existence of coordinates satisfying the column test. Ordered
pair injectivity identifies the coordinates. This construction works
also when a carrier is empty.

This original Base draft uses only the public parent modules
`relations` and `subset`. The binary union and bounded filter are
defined here. The conditional proof precedes the filter and uses no
existence theorem or B85 import.

## Scoped evidence

The saved screen covered 321 comparisons across 78 series, including
earlier STOPs. No duplicate was found. B85 studies the greatest
solution of a composition inclusion. B74 and B75 study row equality.
The universal preimage algebra concerns subsets under a fixed relation.

Finite controls enumerated all triples for each law on 60 carrier size
triples with sizes zero through three and sum at most seven. Each
identity passed 2,806,841 cases. Each variance held in 270,404 comparable
cases, with 150,185 strict inclusions in each direction.

| Record | Value |
| --- | --- |
| Base parent | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statements SHA-256 | `aeeb9deff1ab8f7379ff89bfecefa08ec41141280b567ea5d827e318a5cd9c6d` |
| Module SHA-256 | `74228f23b9d452fe250b15e1b4a270e735fd6a4ce0e5a95cb86d4851b59cb443` |

The sole comparison 001 returned `success=true`. Locked, offline
metadata and verification both exited 0 with empty stderr. The seven
input hashes matched in all four snapshots. The saved processor record
and source guard document the six-atom limit. No independent build
attestation or per-step trace is available.

Local draft pending independent review. No replay, Kernel or pin
changes, formal Gate execution or admission.
