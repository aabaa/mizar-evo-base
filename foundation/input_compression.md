# N7M14 · Reducing two input groups

[SeparateInputCompression](src/input_compression.miz#L69-L76) fixes $R$ and
takes $A=U'\subseteq U$ and $B=V'\subseteq V$. Write $xRy$ for
$\langle x,y\rangle\in R$. The [joint tests](src/input_compression.miz#L6-L27)
express sharing and point closure on a union directly.

$$
J_{U,V}(y)\iff\forall u\in U\cup V\;\;uRy,\qquad
P_{U,V}(x)\iff\forall y\;(J_{U,V}(y)\Rightarrow xRy).
$$

Points and attributes range over all objects. Empty groups share every
attribute. The proof requires no supplied union, difference or closure set.

## When does the closure stay the same?

For each $y$ originally **unshared** on $U\cup V$, at least one row
lacking $y$ must survive in $A$ or $B$. This condition is also sufficient.

[Equality](src/input_compression.miz#L216-L289) shows that reduction can
only shrink the closure. An old point survives every new test exactly
when it holds every attribute now shared. To keep **all** old points,
every such attribute must already have been shared, since each original
input is itself an old point. [Survival](src/input_compression.miz#L323-L378)
expresses this requirement by taking the contrapositive at each $y$.
The side that supplies a nonholder may vary with $y$.

## When do the two reductions cause a loss together?

Suppose $P_{A,V}=P_{U,V}=P_{U,B}$ pointwise. Then

$$
\begin{aligned}
&\exists x\;(P_{U,V}(x)\land\neg P_{A,B}(x))\\
&\quad\iff\exists y\;\bigl(J_{A,B}(y)
\land(\exists u\in U\setminus A\;\neg uRy)
\land(\exists v\in V\setminus B\;\neg vRy)\bigr).
\end{aligned}
$$

Fix a newly shared $y$. If all of $U$ held $y$, then $U\cup B$ would
share it, contradicting the equality for reducing $V$ alone. Likewise
$A\cup V$ rules out all of $V$ holding $y$. Since $A$ and $B$ share
it, both misses lie in the respective removed parts.
Conversely, either missing row was an old closure point and fails the
new test. [NewTest](src/input_compression.miz#L446-L466) uses one $y$
throughout. The [two existential row quantifiers](src/input_compression.miz#L36-L48)
allow the same object.

For example, let $U=\{p,q\}$ and $V=\{p,r\}$. Keep $A=\{q\}$ and
$B=\{r\}$. If $q,r$ hold $y$ and $p$ lacks it, either reduction alone
leaves the original union intact. Together they lose $p$, the unique
nonholder on both removed sides.

The [statement](src/input_compression.miz#L50-L76) writes the second
equivalence as failure of universal point preservation iff failure of
universal exclusion of the double gap. [Safe and Complete](src/input_compression.miz#L468-L501)
prove both directions. [NoLoss and NoGap](src/input_compression.miz#L503-L545)
also produce explicit existentials for the lost point and the attribute.

## Prior results used in the proof

This original Base candidate follows [Formal #39, item 14](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8295985397).
The isolated source imports only relations and subset. It derives the
needed parts of both prior proofs locally.

- [#199, lines 6–45 and 93–181](https://github.com/aabaa/mizar-evo-base/blob/09cf89a17641126540baae272cb1ebc1a585bc1c/foundation/src/input_union.miz#L6-L181)
  identifies union sharing with the conjunction of the two sharing tests.
  [Sharing](src/input_compression.miz#L80-L124) substitutes the membership
  disjunction for the union. [Own](src/input_compression.miz#L127-L146)
  uses it to test an original row. [Reverse](src/input_compression.miz#L178-L210)
  uses it in the other direction to recover sharing from all original rows.
- [#182, lines 5–44 and 78–162](https://github.com/aabaa/mizar-evo-base/blob/7528fb6101fe191228f8912d3ea383ff227435da/foundation/src/attribute_implication.miz#L5-L162)
  supplies the shared and joint predicates and AC1's reversal of inclusion.
  [Lift and Criterion](src/input_compression.miz#L148-L214) specialize
  AC1 to the joint tests. The proof applies it to [both reductions](src/input_compression.miz#L373-L377),
  to [each single equality](src/input_compression.miz#L418-L460) and to
  [simultaneous loss](src/input_compression.miz#L500-L545).
- [#199, lines 62–67 and 277–304](https://github.com/aabaa/mizar-evo-base/blob/09cf89a17641126540baae272cb1ebc1a585bc1c/foundation/src/input_union.miz#L277-L304)
  gives the nonholder argument. [Nonholder and Missing](src/input_compression.miz#L291-L337)
  add the converse and apply it to each reduced group.
  [Removed](src/input_compression.miz#L380-L415) adds the exclusion of
  surviving rows and is used [twice](src/input_compression.miz#L461-L465).

## Comparison status

The sole locked, offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` passed with exit 0 and
empty stderr. All seven input hashes were unchanged. The structural
check counted 125 justifications, each within six atoms. Separate finite
checks covered 2,113,105 reduction cases. Independent saved-evidence
audit and formal admission remain pending. The stopped single-removal
comparison was neither used as a premise nor rerun.
