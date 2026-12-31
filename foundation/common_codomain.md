# B83 · Rectangles from maps into a common codomain

[CommonCodomainRectangle](src/common_codomain.miz#L67) is an original Base
draft. Its inputs are the supplied graphs $F$ of $f:A\to C$ and $G$ of
$g:B\to C$. Each graph is bounded by its specified product, total on its
source and single-valued. Neither map needs to be injective or surjective.

## Construction and proof

[MatchingPairsDef](src/common_codomain.miz#L23) separates a set $R$ from
$A\times B$ using a common output $c\in C$ of the two graph edges.
The [pair test](src/common_codomain.miz#L127) recovers both coordinates
and uses the input bounds to show every match survives the cut. Thus
$$
  xRy \iff f(x)=g(y) \qquad (x\in A,\ y\in B).
$$
The [value test](src/common_codomain.miz#L239) states this directly for
the actual outputs $u,v$ of the supplied graphs. The proof constructs
$R$ without assuming a pullback or supplying a row family.

* **[Rectangularity](src/common_codomain.miz#L298).** Suppose $xRy$,
  $zRy$ and $zRw$. The middle edge gives $c=f(z)=g(y)$. The first
  edge gives $f(x)=c$ and the last gives $g(w)=c$. Hence $xRw$.
* **[Domain](src/common_codomain.miz#L350).** Any partner $y$ witnesses
  $f(x)\in g[B]$. Conversely, when $f(x)\in g[B]$, the witness for range
  membership gives a partner. Extensionality gives the set equality
  $D=\operatorname{dom}R=f^{-1}[g[B]]$.
* **[Rows](src/common_codomain.miz#L461).** Each row is the fiber
  $R[x]=\{y\in B\mid g(y)=f(x)\}$. Equal values therefore give equal
  rows. For $x,z\in D$ with $R[x]=R[z]$, take $y\in R[x]$. Then
  $y\in R[z]$ and single-valuedness of $G$ gives $f(x)=g(y)=f(z)$.
  The theorem guards both keys by membership in $D$.

The guard matters even if $R$ is inhabited. Take $A=C=\{0,1,2\}$,
$f$ the identity, $B=\{0\}$ and $g(0)=0$. Then $R=\{(0,0)\}$.
Rows 1 and 2 are both empty, although $f(1)\ne f(2)$.

## Local comparison

The screen covered 327 saved comparisons in 84 series, including STOPs.
B18 constructs the pullback, B33 identifies projection images and B76
characterizes rectangularity for arbitrary relations. The combined
rectangle and occupied-row result for the two supplied maps was distinct.
The only imports are the parent modules `relations` and `subset`.

Independent finite checks covered 131,909 map pairs with all three carrier
sizes from zero through four, including 1,372,086 three-edge paths and
938,032 ordered pairs of occupied rows. Removing the domain guard produced
85,060 false reflections, all on empty rows.

Comparison `001` was the sole run. Locked, offline metadata and verification
both exited 0 with empty stderr. Verification returned `success=true`.
All seven input hashes matched before and after both stages. The saved
processor record and source document the six-atom limit. There is no
per-step runtime atom trace or independent build attestation.

| Item | Identifier |
| --- | --- |
| Base parent | `966bd357269e7e20ad62211fa444f634ef034749` |
| Fixed processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement SHA-256 | `b742ac3bd550c9091780ed332229d3d62138e19542129809e3997332f7c53e8d` |
| Module SHA-256 | `9030081fd7288b6bc2ba208c98242517ef7501be8242570745d930861efbfb3e` |

Independent review and admission remain pending. No replay, pin change,
Kernel change or Gate execution.
