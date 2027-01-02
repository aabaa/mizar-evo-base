# Exchanging one edge of a minimal rectangular generator

[MinimalRectangleEdgeExchange](src/minimal_rectangle_edge_exchange.miz#L91)
is an original Base comparison candidate for N11M01. Fix a set $R$ and write
$H(U)=R\cap(\operatorname{dom}U\times\operatorname{ran}U)$.
Let $S\subseteq R$ consist of ordered pairs and be inclusion-minimal for
$H(S)$. Choose $e=(a,b)\in S$ and $f=(c,d)\in H(S)\setminus S$. Write
$D=S\setminus\{e\}$ and $T=D\cup\{f\}$. The proof
[constructs $T$](src/minimal_rectangle_edge_exchange.miz#L839) and treats
every set satisfying its membership law.

## Preserving the cut

The lost starts and ends are $X=\operatorname{dom}S\setminus\operatorname{dom}D$
and $Y=\operatorname{ran}S\setminus\operatorname{ran}D$. Then

$$
H(T)=H(S)\quad\Longleftrightarrow\quad
X\subseteq\{c\}\ \land\ Y\subseteq\{d\}.
$$

Every surviving edge lies in $H(S)$, as does $f$. Thus $T\subseteq H(S)$
and leastness gives $H(T)\subseteq H(S)$. For the reverse inclusion,
each edge of $S$ must lie in $H(T)$, forcing both projections of $S$ into
the corresponding projections of $T$. Conversely those two inclusions
put every edge of $H(S)$ in $H(T)$, since the ambient set stays fixed.
This [comparison](src/minimal_rectangle_edge_exchange.miz#L746) works
even though $T$ contains an edge outside $S$.

[Starts](src/minimal_rectangle_edge_exchange.miz#L565) and
[EndsAt](src/minimal_rectangle_edge_exchange.miz#L634) split a projection
witness in $T$ into a surviving edge or $f$. Hence the two projections are
$\operatorname{dom}D\cup\{c\}$ and $\operatorname{ran}D\cup\{d\}$.
[Restore](src/minimal_rectangle_edge_exchange.miz#L704) converts the
two inclusions into the tests on $X,Y$ at
[Rows, Columns and Same](src/minimal_rectangle_edge_exchange.miz#L897).

Only $a$ and $b$ can disappear on their respective sides. Original
minimality forces at least one to disappear. If both disappear,
[Blocked](src/minimal_rectangle_edge_exchange.miz#L994) forces $a=c$
and $b=d$ under cut equality. This would put $f=e$ in $S$.

## Minimality after the exchange

$T$ is inclusion-minimal for **its own cut** iff each $(x,y)\in T$ has
a private start or a private end in $T$. That is, deleting this pair
from $T$ loses $x$ from the domain or $y$ from the range. For minimal
generation of the **original cut**, require both restoration and this
test on all of $T$. There is no finiteness assumption.

For example, take $S=\{(0,1),(1,0),(1,2),(2,1)\}$ and
$R=S\cup\{(0,0)\}$. Replace $(0,1)$ by $(0,0)$. The lost start $0$
returns and the end $1$ survived at $(2,1)$. The cut stays $R$, but
$(1,0)$ now shares its start with $(1,2)$ and its end with $(0,0)$.
Removing $(1,0)$ preserves the cut.

## Exact proof dependencies

The comparison has one candidate module alongside the six fixed Base
files. The needed derivations are local to the theorem. The supplied
Git, published and saved comparison copies agree for each dependency.

* [#232, RectangularCutJoin](https://github.com/aabaa/mizar-evo-base/blob/ce4b14350d058ec284027de882cea56b36e46c6c/foundation/src/rectangular_cut_join.miz#L57)
  has SHA-256 `c3139f60c4df11502c8d8219e6a831e48a820c61f5b2e098b11e39bf8cdf2e68`.
  Use $U$ twice with its own domain and range, so each union projection
  law reduces to itself. Lines 2–16 and 104–121 give the shared definitions
  and [Ends](src/minimal_rectangle_edge_exchange.miz#L121). The containment
  argument at 103–160 specializes to [Upper](src/minimal_rectangle_edge_exchange.miz#L273)
  for pair subsets of $S\subseteq R$. Lines 229–276 and 309–323 give
  [Factors and BoxBound](src/minimal_rectangle_edge_exchange.miz#L141),
  composed at 216–227. The resulting leastness implication
  [Forced](src/minimal_rectangle_edge_exchange.miz#L229) applies at 753 to
  $T\subseteq H(S)$. Lines 769 and 778 use the two factor implications
  separately. Line 893 applies this comparison with the bound proved at
  870–886. Neither input has to be a cut.
* [#271, MinimalRectangleGenerators](https://github.com/aabaa/mizar-evo-base/blob/bd21a085cc78d40fa7925167b84799a43d644ae8/foundation/src/minimal_rectangle_generators.miz#L52)
  has SHA-256 `87534ec6e176eb14a17ae3679e5a8c8b351ac78dcb0d73a2708e007d063d3570`.
  Lines 2–50 are retained verbatim. [Generators](src/minimal_rectangle_edge_exchange.miz#L267)
  reuses containment, monotonicity, recovery, the deletion test and both
  directions of the arbitrary-subset criterion from 131–164, 230–250,
  258–382 and 389–530. [Old](src/minimal_rectangle_edge_exchange.miz#L809)
  applies it to $S$ at 811, giving containment and the private endpoint
  used at 820–828. For $T$, [Sub and Shape](src/minimal_rectangle_edge_exchange.miz#L944)
  prove ambient inclusion and ordered-pair shape from the exchange law and
  the old cut bound. [Criterion](src/minimal_rectangle_edge_exchange.miz#L985)
  applies the same result again at 989, independently of cut equality.
