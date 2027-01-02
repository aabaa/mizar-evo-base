# Minimal generators of a rectangular cut

[MinimalRectangleGenerators](src/minimal_rectangle_generators.miz#L52)
is an original Base comparison for N9M08. Fix $R$ and let $S\subseteq R$
consist of ordered pairs. For any $U\subseteq S$, write

$$
H(U)=R\cap(\operatorname{dom} U\times\operatorname{ran} U).
$$

This is the least rectangular cut of $R$ containing $U$. The input need
not itself be a cut. No finiteness or nonemptiness assumption is needed.

## Deletion and minimality

Take $e=(x,y)\in S$ and $D=S\setminus\{e\}$. Then

$$
H(D)=H(S)\iff (\exists v\ (x,v)\in D)\land(\exists u\ (u,y)\in D).
$$

[Single](src/minimal_rectangle_generators.miz#L321) reduces equality to
$e\in H(D)$ because every other generator already lies in $D$.
[Deletion](src/minimal_rectangle_generators.miz#L362) uses $e\in R$ to
reduce this test to the two projections. The two witnesses are
[distinct](src/minimal_rectangle_generators.miz#L383). If $(x,v)=(u,y)$,
then $v=y$ and the first witness would be the deleted edge.

Consequently **$S$ is inclusion-minimal exactly when each edge has an
exclusive first coordinate or an exclusive second coordinate**. Exclusivity
is measured in $S$, separately for each coordinate. The choice of coordinate
may vary from edge to edge.

* [Necessity](src/minimal_rectangle_generators.miz#L390) follows by applying
  minimality to each proper deletion.
* [Sufficiency](src/minimal_rectangle_generators.miz#L438) considers any
  $T\subseteq S$ with $H(T)=H(S)$. If $e\in S$ were missing from $T$,
  then $T\subseteq D\subseteq S$. Monotonicity would give
  $H(T)\subseteq H(D)\subseteq H(S)$, contradicting the exclusive endpoint.
  Thus $T=S$.
* [The empty set](src/minimal_rectangle_generators.miz#L76) generates
  the empty cut for every $R$. Its only subset is itself and the endpoint
  condition holds vacuously.

For example, let $R=S=\{(0,0),(0,1),(1,0)\}$. Removing $(0,0)$ preserves
the cut because $(0,1)$ supplies its row and $(1,0)$ its column. The
remaining two edges are minimal generators. The absent $(1,1)$ stays absent.

## Use of #232

The saved [RectangularCutJoin source](https://github.com/aabaa/mizar-evo-base/blob/ce4b14350d058ec284027de882cea56b36e46c6c/foundation/src/rectangular_cut_join.miz#L57)
has SHA-256 `c3139f60c4df11502c8d8219e6a831e48a820c61f5b2e098b11e39bf8cdf2e68`.
The Git, published and saved comparison copies agree. The isolated package
imports only [relations](src/relations.miz) and [subset](src/subset.miz).
It preserves #232 lines 2–16, including the domain and ordered-pair
conditions, and derives the needed specialization locally.

Use $U$ for both inputs of #232. Its union projection laws reduce to
membership in $\operatorname{dom} U$ and $\operatorname{ran} U$.
[Ends and Upper](src/minimal_rectangle_generators.miz#L112) specialize
#232 lines 103–160, inheriting ambient inclusion and pair shape from $S$.
[Least](src/minimal_rectangle_generators.miz#L167) uses #232 lines 234–274
and adapts lines 309–323. Each witnessed row and column must lie in the
corresponding factor of any competing cut. No hypothesis from the
two-cut difference formula is needed.

[Forced](src/minimal_rectangle_generators.miz#L230) applies leastness
with the factors of $H(V)$, giving $U\subseteq H(V)\Rightarrow
H(U)\subseteq H(V)$. Together with containment this proves
[monotonicity](src/minimal_rectangle_generators.miz#L258) and
[recovery](src/minimal_rectangle_generators.miz#L297). For $T\subseteq S$,
$H(T)=H(S)$ iff $S\subseteq H(T)$. Both deletion and the arbitrary-subset
argument use this equivalence.

## Comparison status

The sole locked offline comparison with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned exit 0, JSON success
and empty stderr. All seven inputs retained their hashes, including six
support files from Base `966bd357269e7e20ad62211fa444f634ef034749`.
The static count was 120 justifications with at most six estimated atoms
each. A separate finite check on sides of size 0–3 covered 21,304 choices
of $R,S$, 62,140 deletions and 270,763 subsets $T$, including all 689
empty-generator cases. Independent audit and admission remain pending.
