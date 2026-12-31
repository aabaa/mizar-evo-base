# B68 · Disagreement under partial postcomposition

**Local draft · STOP on comparison 001.** The fixed verifier returned
`base: postcomposition_disagreement: kernel.theorem.unproved` with no
failing step. The [exact submission](comparison/postcomposition_disagreement.miz.stopped#L77-L99)
is preserved outside the active package. The proof below is mathematical.
No machine verification or admission credit is claimed.

## One criterion for preservation of disagreement

For partial maps $R,S$ from $A$ to $B$ and $T$ from $B$ to $C$, compare
values only where **both** maps being compared are defined. Put

$$
D(F,G)=\{x\in\operatorname{dom}F\cap\operatorname{dom}G\mid F(x)\ne G(x)\},
\qquad D=D(R,S),\quad E=D(T\circ R,T\circ S).
$$

Then $E\subseteq D$, with the exact equality criterion

$$
D=E\quad\Longleftrightarrow\quad
\forall x\in D,\quad
\{R(x),S(x)\}\subseteq\operatorname{dom}T
\quad\text{and}\quad
T\text{ is injective on }\{R(x),S(x)\}.
$$

The condition on each two-element set is written in the submission as
existence of two distinct outputs. It imposes no condition at an
agreement or at an input with a missing first value.

### Proof

Separate both sets inside $A$. Membership in $D$ requires actual edges
$xRa,xSb$ with $a\ne b$. Membership in $E$ requires edges
$xRa,xSb,aTz,bTw$ with $z\ne w$.

* [Inclusion](comparison/postcomposition_disagreement.miz.stopped#L101-L198).
  If $a=b$, single-valuedness of $T$ forces $z=w$. Thus any witness
  for $E$ supplies the two unequal middle values needed for $D$.
* [Sufficiency](comparison/postcomposition_disagreement.miz.stopped#L201-L260).
  Take the unequal values at any $x\in D$. Definedness and injectivity
  on this pair supply distinct $z,w$, so $x\in E$. Together with
  inclusion this gives equality by extensionality.
* [Necessity](comparison/postcomposition_disagreement.miz.stopped#L429-L487).
  Suppose $D=E$ and fix $xRa,xSb$ with $a\ne b$. The input belongs
  to $E$, which supplies two paths ending in distinct values. Their
  middle points [must be $a$ and $b$](comparison/postcomposition_disagreement.miz.stopped#L263-L336)
  by single-valuedness of $R$ and $S$ respectively. Hence $T$ is
  defined and injective on that pair.

On the common composite domain
$W=\operatorname{dom}(T\circ R)\cap\operatorname{dom}(T\circ S)$,
the only lost disagreements are collisions. In particular,
$E=D\cap W$ if $T$ is injective on its domain. For $E=D$ one must
also retain both outputs at each original disagreement. The result
allows empty carriers and empty domains.

### Limits

With one input $x$, let $R(x)=0$ and $S(x)=1$. If $T(0)=T(1)=2$,
then $W=D=\{x\}$ but $E=\varnothing$. Thus even on the same domain
there is **no unconditional converse**. If instead $T$ has only
the edge $0\mapsto 2$, it is injective but $W=E=\varnothing$.

Conversely, take three inputs with rows $(R(x),S(x))$ given by
$(0,2),(1,2),(3,3)$. Set $T(0)=T(1)=0$, $T(2)=1$ and leave $T(3)$
undefined. Both disagreement sets consist of the first two inputs.
The collision and the missing value are harmless here.

## Scope and evidence

The screen matched 308 saved comparisons across 65 series. B32's
total-map equalizers remain stopped. B54 treats agreement of whole
rows after a partial injection, including two empty rows. B29 tests
all pairs in the image of one total map. Here two partial maps select
which pairs must survive, and the postmap may merge values. B49 and
B50 concern row agreement and a shared first map respectively. B53,
B56 and B58 remain closed. B62 addresses idempotence, B65 recoverable
edges, B66 local units and B67 containment. No separate B63 or B64
record was located. No equivalent criterion was identified.

This original draft uses only the parent relations and subset modules.
All seven inputs matched their original hashes after both stages.
Locked, offline metadata exited 0 and verification exited 1. Both
stderr streams were empty. The six-atom limit was unchanged. No retry,
old replay, installation, build, pin change or normal admission occurred.

| Record | Identity |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Native executable SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Submitted module SHA-256 | `8c5ac2933a89fecfc02b06b735e147e485d6520e099b2dcf36364b806d979ab6` |
| Statement SHA-256 | `be8843d9b246e267674771673b4c3c3e0efb7c8edd759e575b7ecd1d39cb7e85` |

Finite controls on carrier sizes 0 through 3 agreed with a separate
row count for 462,366 triples and 252,660 strict inclusions. Of these
strict cases, 69,936 involved only collisions, 171,204 only missing
outputs and 11,520 both causes. These checks give finite evidence only.
