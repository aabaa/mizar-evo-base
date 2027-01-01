# N3M14 · Changing representatives in the fibres of F

[NormalizationRepresentativeChange](src/normalization_representative_change.miz#L129-L173)
is an original Base comparison draft for Formal #39, owner comment
8290558376, item 14. The single offline comparison passed. Independent
review is pending.

Let $F:A\to B$ and $G,H:B\to A$ be total maps satisfying
$FGF=F=FHF$. Read products from right to left. Put $E=GF$ and $D=HF$.
Then $ED=E$ and $DE=D$. The restrictions

$$
D|_{\mathrm{Fix}(E)}:\mathrm{Fix}(E)\longrightarrow\mathrm{Fix}(D),
\qquad
E|_{\mathrm{Fix}(D)}:\mathrm{Fix}(D)\longrightarrow\mathrm{Fix}(E)
$$

are inverse bijections. Corresponding points have equal $F$-values.
Moreover $\mathrm{Fix}(E)=\mathrm{Fix}(D)$ exactly when $E=D$ everywhere.

For example, take $A=B=\{0,1\}$ and $F=(0,0)$ in input order. With
$G=(0,1)$ and $H=(1,0)$ the fixed points are respectively 0 and 1.
The restrictions exchange those points and both have $F$-value 0.
With the same $G$ and $H=(0,0)$ the composites agree even though the
return maps differ at 1. Neither surjectivity nor inhabitedness is needed.

## Graph statement and proof

The statement supplies $E,D\subseteq A\times A$ by their exact edges.
It writes the two hypotheses as $FE=F$ and $FD=F$. In the source
`composes(F,G,E)` traverses first $F$, then $G$.
[Compose](src/normalization_representative_change.miz#L242-L399)
derives totality and single-valuedness of the supplied composites.
The restriction laws quantify over every edge from a fixed point,
so they apply to the unique output at each such point.

1. [Recover and Preserve](src/normalization_representative_change.miz#L530-L622)
   take $u=F(x)$ and $a=E(x)$. Reading the two compositions gives
   $G(u)=a$ and $F(a)=u$. The proof exhibits $u$ as a common value.
   [Normalize](src/normalization_representative_change.miz#L624-L685)
   uses these links to derive $E(x)=E(y)\iff F(x)=F(y)$, and likewise
   for $D$.
2. [Move and Across](src/normalization_representative_change.miz#L689-L787)
   use the fibre equivalence at the repeated output $u$ to transfer
   an arbitrary $E$-value in either direction. For $y=D(x)$ the
   common value exists by the previous step. Thus
   [Absorb](src/normalization_representative_change.miz#L789-L850)
   gives $E(x)=z\iff E(D(x))=z$ for every $z$. Exchanging the maps
   proves $DE=D$. Taking the same map twice gives idempotence.
3. [Change](src/normalization_representative_change.miz#L854-L919)
   starts at $E(x)=x$. Then $y=D(x)$ satisfies $D(y)=y$ and
   $E(y)=x$, with $F(y)=F(x)$. The reverse calculation starts
   at a $D$-fixed point.
4. [Include and Criterion](src/normalization_representative_change.miz#L923-L1018)
   use coincidence of the fixed predicates at $y=D(x)$ to get
   $E(y)=y$. Hence $E(x)=E(y)=D(x)$. The converse tests the global
   edge equivalence on the diagonal.

## Exact dependency and overlap

Base #121, published head `775848e44e541f08d47893e9d9a7c2bfe4f828bf`,
contains `foundation/src/normalization_image_fibers.miz`. The published
module matches the saved B57 comparison input byte for byte. Its
[original theorem](https://github.com/aabaa/mizar-evo-base/blob/775848e44e541f08d47893e9d9a7c2bfe4f828bf/foundation/src/normalization_image_fibers.miz#L115-L146)
uses total $F,G$, builds $P=FG$ and $Q=GP$, and assumes $PF=F$ for
the identifications. Its proof of equal fibres only needs the two
functional graphs and the linked values. We rederive that part locally
on $A$ with $(P,Q)=(F,E)$, then with $(F,D)$ and $H$ in place of $G$.

| #121 lines | Use in this module |
| --- | --- |
| 7–40, 87–101 | Lines 6–39 and 41–55 keep the graph, link and fibre definitions private. |
| 148–212, 219–228, 281–419, 486–512 | Lines 175–428 derive the graph rules and read the remaining edge given the first value. |
| 684–752 | Lines 530–569 recover the two linked edges from the equations on $A$. |
| 754–851 | Lines 429–526 reproduce the functional transport and fibre proof. Lines 661–684 apply it. |
| 95–101 | Lines 701–732 use the fibre condition to identify a second output. Lines 769, 774 and 846–848 transfer it to the mixed product. |

Only `.relations` and `.subset` are imported. The local screen covered
686 distinct theorem names, including stopped drafts. No equivalent
full target was found. B48 (#120) already compares fixed parts under
the additional equations $GFG=G$ and $HFH=H$. Its uniqueness result
receives no new credit here. B35 and B61 compare opposite composites.
This proof derives the mixed products for two choices of representatives
of a common map and preserves the specified value along the bijection.

## Comparison record

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| #121 module | `68c8e0d571fa0f500717c79a7b60a4ad617bf3a08b73e23d64a8c13b0dbfeb94` |
| Statement | `2c08a6bdeebe1568283e7c6afed8f3bd1c0fea3e8fb4aa619b934db11eef43b1` |
| Module | `044807b85425438220e01e439ec62dc790d82508edbc57666c7f8b04d12835a1` |

One fresh locked offline comparison returned exit 0, JSON success and
empty stderr. All seven inputs and the executable retained their hashes.
The six-atom limit was unchanged. Static counts for 182 justifications
are estimates. The verifier emits no per-step counts.

A separate finite check covered all 593,265 qualifying triples with
each carrier size from zero through four. In 426,962 cases the
representatives changed. In 157,128 cases the two composites agreed
despite distinct return maps. These checks carry no proof credit.

Comparison only. No replay, admission, coverage, pin, signature,
shared environment, solver, Kernel, TCB or merge change.
