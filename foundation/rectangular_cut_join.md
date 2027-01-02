# Least rectangular cut containing two edge sets

[RectangularCutJoin](src/rectangular_cut_join.miz#L57) is an original Base
comparison for N5M09. Write $C_R(X,Y)=R\cap(X\times Y)$. Let $S,T\subseteq R$
consist of ordered pairs. The theorem allows arbitrary other members of $R$.

For $U=S,T$ write $D_U=\operatorname{dom}U$ and $E_U=\operatorname{ran}U$.
The supplied sets $D,E$ have the membership laws of $D_S\cup D_T$ and
$E_S\cup E_T$. These are exactly the projections of $S\cup T$, since an
edge witnessing either coordinate belongs to at least one input.
The least cut containing both sets is $H=C_R(D,E)$.

* [Containment](src/rectangular_cut_join.miz#L103). Each old edge
  witnesses both its coordinates and lies in $R$. The pair hypotheses
  let this argument cover every member of $S$ and $T$.
* [Leastness](src/rectangular_cut_join.miz#L222). If $C_R(X,Y)$ contains
  both sets, each row witness forces its first coordinate into $X$ and
  each column witness forces its second into $Y$. Thus $D\subseteq X$
  and $E\subseteq Y$. Every member of $H$ survives this competing cut.

## Which edges are new?

When both inputs are cuts, [the exact difference](src/rectangular_cut_join.miz#L353) is

$$
H\setminus(S\cup T)=R\cap\left(
  ((D_S\setminus D_T)\times(E_T\setminus E_S))
  \cup ((D_T\setminus D_S)\times(E_S\setminus E_T))
\right).
$$

For an edge of $R$, the cut criterion tests membership in each input by
its two projections. A new edge has both endpoints represented, but
neither input represents both. A shared endpoint would therefore put
the edge in the input representing the other endpoint. This leaves
exactly the two opposite choices of exclusive endpoints. Conversely,
each such edge of $R$ lies in $H$ and fails both input tests.

For example, take $S=\{(0,0)\}$, $T=\{(1,1)\}$ and
$R=S\cup T\cup\{(0,1)\}$. Both inputs are cuts and only $(0,1)$ is
added. The full box in [#196](https://github.com/aabaa/mizar-evo-base/pull/196)
would also contain $(1,0)$. An empty input contributes no coordinates.
If both inputs are empty then $H$ is empty. With one empty input and
the other a cut, $H$ equals that cut. The cut hypothesis matters for
the difference formula. With the same $R$, a single input containing
both diagonal edges and an empty second input still force $(0,1)$.

## Source and comparison

The saved [#147 RectangularCutCriterion](https://github.com/aabaa/mizar-evo-base/blob/493c46bbf8c072260f984fa8a71189b550c7f86c/foundation/src/rectangular_cut.miz#L31)
has SHA-256 `39da79d9baddd5aae065345f6d8017c59df55cc360f22d8e3e3ba841db8de95b`.
[Lines 2–29](src/rectangular_cut_join.miz#L2) preserve its imports,
`DomainDef`, `PairRelationDef`, `CutDef` and `EndsDef` verbatim.
[Lines 58–60](src/rectangular_cut_join.miz#L58) apply its lines 32–33
to each input. The isolated package imports only [relations](src/relations.miz)
and [subset](src/subset.miz). [Lines 325–372](src/rectangular_cut_join.miz#L325)
rederive the needed implication from #147 lines 50–89 and specialize
it twice. [Lines 388–413](src/rectangular_cut_join.miz#L388) use both
instances within $R$ and restore the ambient membership test.

The sole locked, offline comparison used processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` and the six unchanged support
files from Base `966bd357269e7e20ad62211fa444f634ef034749` plus this module.
It returned exit 0, JSON success and empty stderr. All seven hashes
were unchanged. The static check counted 92 justifications with at most
six atoms each. A separate finite check enumerated 1,985,312 triples
on sides of size 0–3, including 218,654 pairs of cuts and 41,919 cases
with at least one empty input. Independent audit and admission are pending.
