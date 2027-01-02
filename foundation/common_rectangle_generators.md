# Common edges of two rectangular generators

[CommonRectangleGenerators](src/common_rectangle_generators.miz#L88) is an
original Base comparison for N11M14. Fix an ambient set $R$. Let $S,T\subseteq R$
consist of ordered pairs, put $I=S\cap T$, and write

$$
H(U)=R\cap(\operatorname{dom} U\times\operatorname{ran} U).
$$

Suppose $H(S)=H(T)$. Then the two generators have the same domain and
range. **The common edges generate that cut exactly when every original
row and every original column still has a common edge.**

$$
H(I)=H(S)\iff
\operatorname{dom} S\subseteq\operatorname{dom} I
\quad\land\quad
\operatorname{ran} S\subseteq\operatorname{ran} I.
$$

The two inclusions are automatically equalities when they hold, since
$I\subseteq S$. The theorem allows infinite and empty inputs. If $S$ is
empty, $T\subseteq H(T)=H(S)=\varnothing$, so both tests hold vacuously.

## Argument and witnesses

[Containment and projection](src/common_rectangle_generators.miz#L333)
give $S\subseteq H(T)$ and $T\subseteq H(S)$. A row in either input
has a partner in that input. The resulting pair belongs to the other
cut, forcing its first coordinate into the other domain. The same
argument for second coordinates gives equality of the ranges.

[Down and TestCommon](src/common_rectangle_generators.miz#L388) first
use $I\subseteq S\subseteq H(S)$ to get $H(I)\subseteq H(S)$.
Conversely, $H(S)\subseteq H(I)$ forces $S\subseteq H(I)$, giving the
two required projection inclusions. If both hold, every pair in $H(S)$
lies in the box of $I$ and already belongs to $R$, hence lies in $H(I)$.

[Missing](src/common_rectangle_generators.miz#L302) and
[RowLoss and ColumnLoss](src/common_rectangle_generators.miz#L432) give
a lost endpoint whenever the cuts differ. The witness statements apply
to **each** such endpoint, including when both kinds are lost.

* For a [lost row](src/common_rectangle_generators.miz#L452) $x$, take
  $(x,v)\in S$ and $(x,w)\in T$. Neither can be common, so they lie
  in $S\setminus T$ and $T\setminus S$, respectively.
* For a [lost column](src/common_rectangle_generators.miz#L507) $y$,
  take $(u,y)\in S\setminus T$ and $(z,y)\in T\setminus S$ by the
  same argument. [Separate](src/common_rectangle_generators.miz#L442)
  proves distinctness in both cases by opposite membership in $T$.

For example, in the full two-by-two box let the two generators share
$(0,0),(0,1)$ and add $(1,0)$ to the first and $(1,1)$ to the second.
Both generate the box. Their common edges retain both columns but lose
row 1, with exactly the two added edges as witnesses.

[Minimality](src/common_rectangle_generators.miz#L563) means that every
subset generating the same cut equals the original generator. When both
inputs are minimal and $I$ generates, apply this rule to $I$ twice to
obtain $I=S$ and $I=T$. Conversely $S=T$ gives $I=S$ even without
minimality. Distinct minimal generators can exist, for example the two
disjoint perfect matchings in the full two-by-two box. No exchange or
single-edge replacement is used.

## Dependencies

The published, Git and saved comparison bytes agree for both predecessors.
The isolated package imports only [relations](src/relations.miz) and
[subset](src/subset.miz). The needed arguments are proved locally.

* [#232 RectangularCutJoin at ce4b143](https://github.com/aabaa/mizar-evo-base/blob/ce4b14350d058ec284027de882cea56b36e46c6c/foundation/src/rectangular_cut_join.miz#L57)
  assumes two pair subsets of the same $R$ and supplies the union
  projections by membership laws. For a repeated input $U,U$ those
  projections are precisely the domain and range of $U$. Lines 2–16
  and 104–121 give the definitions and [Ends](src/common_rectangle_generators.miz#L136).
  The factor argument at lines 229–276 requires only containment in a
  competing cut. [Factors and Project](src/common_rectangle_generators.miz#L191)
  apply it with the factors of $H(V)$ at lines 360, 369, 395 and 417.
  Neither input needs to be a cut.
* [#271 MinimalRectangleGenerators at bd21a08](https://github.com/aabaa/mizar-evo-base/blob/bd21a085cc78d40fa7925167b84799a43d644ae8/foundation/src/minimal_rectangle_generators.miz#L52)
  uses a pair subset of $R$. Its generated cut and arbitrary-subset
  retention definitions at lines 18–23 and 32–42 appear here at
  [lines 18–35](src/common_rectangle_generators.miz#L18).
  [Upper](src/common_rectangle_generators.miz#L155) takes the ambient and
  pair hypotheses directly in the containment proof at lines 131–164.
  [Grow](src/common_rectangle_generators.miz#L254) specializes the box
  argument at lines 213–228 to the projections of $V$. The equality
  test at lines 274–294 is used for both projections and both cuts.
  [KeepS through FullT](src/common_rectangle_generators.miz#L582) apply
  the retention rule from lines 390–396 to the common subset on both sides.

## Comparison record

The first and only locked offline comparison with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned exit 0, JSON success
and empty stderr. All seven frozen files were unchanged. Six support files
match Base `966bd357269e7e20ad62211fa444f634ef034749`. A structural audit
counted 132 justifications with at most five estimated atoms per step.
A separate finite check on grids of sizes 0–3 per side covered 317,142
ordered equal-cut pairs, including 165,972 failures and 18,696 pairs of
minimal generators. Independent saved-evidence audit remains pending.
