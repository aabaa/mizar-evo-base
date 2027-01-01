# N3M10 · Direct images of independent inputs

[RelationalImageCrossInput](src/relational_image_cross_input.miz#L58) is an
original Base result for [owner #39, item 10](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8290558376).
Write $R_y=\{x\mid (x,y)\in R\}$ and likewise for $S_y$. Assume that
for each $y\in B$ one column contains the other. Fix such a $y$ and take
arbitrary sets $U,V$. Write $P=U\cap R_y$ and $Q=V\cap S_y$.

A gap means that $y$ belongs to both $R[U]$ and $S[V]$ but is absent
from $(R\cap S)[U\cap V]$.

| Column inclusion | A gap occurs exactly when | Inclusion ruling it out |
| --- | --- | --- |
| $R_y\subseteq S_y$ | $P\ne\varnothing$, $Q\ne\varnothing$ and $P\cap V=\varnothing$ | $U\subseteq V$ |
| $S_y\subseteq R_y$ | $P\ne\varnothing$, $Q\ne\varnothing$ and $Q\cap U=\varnothing$ | $V\subseteq U$ |

Both rows apply for equal columns. Empty columns cannot yield a gap.
For example, take distinct $a,b$, columns $R_y=\{a\}$ and $S_y=\{a,b\}$,
and inputs $U=\{a,b\}$ and $V=\{b\}$. Both images contain $y$ but the
only common input is $b$, which has no $R$ edge to $y$. Thus even
$V\subseteq U$ allows a gap in the first row.

## Prior condition and proof

[Base #141](https://github.com/aabaa/mizar-evo-base/pull/141) at
`bfaf10f12ec63dd2883022cee360311db2dce639` contains W14
`18499f04c133010a5e500a28a923737a7793976a`.
[RelationalImageMeet, lines 41–50](https://github.com/aabaa/mizar-evo-base/blob/bfaf10f12ec63dd2883022cee360311db2dce639/foundation/src/relational_image_meet.miz#L41-L50)
establishes column comparability as the right side of its same-input
equivalence under product bounds. Here that side is the hypothesis.
Only ordered-pair membership at $y$ is needed, so the new result needs
no ambient input set, totality or uniqueness assumption.

The seven inputs leave room for one proof module. W14's private
`SelectedAtDef`, `ColumnTransferDef` and `ComparableColumnsDef` (lines
6–19 and 35–39) occur verbatim at [lines 6–25](src/relational_image_cross_input.miz#L6-L25).
The source in the published tree and the saved W14 comparison both have
SHA-256 `4740dd30f958e55ad5cd59c07544db0c4f7c185d3f67e1f90c7f10ccc717a0d3`.

- [Lift and Missing](src/relational_image_cross_input.miz#L114-L160)
  specialize column inclusion at the very same witness. If it belongs
  to the other input, it witnesses both intersections.
- [Found](src/relational_image_cross_input.miz#L162-L204) projects a common
  witness to refute exclusion. [Nested](src/relational_image_cross_input.miz#L206-L236)
  uses [SubsetDef](src/subset.miz#L3) to put the first witness in the other input.
- [First and Second](src/relational_image_cross_input.miz#L261-L294)
  apply the argument in both orders using [SetIntersectionDef](src/relations.miz#L3)
  for the same two intersections.
- [Choice](src/relational_image_cross_input.miz#L246-L259) specializes W14's
  condition at $y$. [Exhaustive](src/relational_image_cross_input.miz#L296-L314)
  uses this choice to conclude that every gap satisfies at least one exclusion.

## Local comparison

One locked offline comparison on Base `966bd357269e7e20ad62211fa444f634ef034749`
with the six-atom processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`
returned JSON success, exit 0 and empty stderr. All seven input hashes
and the executable hash were unchanged. The new module's SHA-256 is
`7b6a21a64a57db5799a99bbb9ff4886e0c80be04c23539f1980f423c2411de45`.
Formal admission remains pending.
