# Adding a third order to a common comparison

[TripleReflexiveReversal](src/triple_reflexive_reversal.miz#L164) is an
original Base result for [N6M14, item 14](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8294648146).
Let $R,S,T$ be antisymmetric, transitive relations on $A$. On distinct
points each has the same undirected support. Write $I$ for the diagonal
of $A$ and supply the sets

$$
P=I\cup R,\quad Q=I\cup S,\quad W=I\cup T,\quad
H=P\cap Q,\quad K=H\cap W.
$$

Write $C_X$ for pairs comparable in $X$ and $F_{XY}$ for pairs on which
$X$ and $Y$ contain opposite directions. Both tests here concern
distinct points of $A$. Then

$$
C_R\setminus C_K=F_{PQ}\cup F_{PW},\qquad
K=H\quad\Longleftrightarrow\quad F_{PW}\subseteq F_{PQ}.
$$

On each lost pair exactly one order takes the minority direction.
The [definitions](src/triple_reflexive_reversal.miz#L100) test the
minority by directed edges and each binary loss by incomparability in
the corresponding intersection. The three possibilities are exhaustive.

| Minority | Intersections losing the pair | Intersection retaining it |
| --- | --- | --- |
| $P$ | $P\cap Q$, $P\cap W$ | $Q\cap W$ |
| $Q$ | $P\cap Q$, $Q\cap W$ | $P\cap W$ |
| $W$ | $P\cap W$, $Q\cap W$ | $P\cap Q$ |

For example, take $R=\{(a,b)\}$, $S=\{(b,a),(b,b)\}$ and
$T=\{(b,a),(a,a)\}$ on $\{a,b\}$. The minority is $P$ and both
$H$ and $K$ are the diagonal despite the reversal. If instead $S=R$
with $T$ unchanged, the minority is $W$ and $K$ is strictly smaller
than $H$. Arbitrary initial loops disappear as a distinction on
completion. Unsupported pairs never count as losses. Empty and
singleton carriers give $H=K=I$.

## Use of Base #224

The saved [#224 source](https://github.com/aabaa/mizar-evo-base/blob/b37aaefef05e43d924868e7809452a1a8bddda56/foundation/src/reflexive_completion_reversal.miz)
matches the published tree and frozen comparison input. Its SHA-256 is
`0ea21f284bf73f8a224a62f2acaa70334dc3c5869a325f978b23a2bc470fde2b`.
The seven inputs leave one proof module alongside the six shared Base
files. The module imports relations and subset and derives the needed
parts of #224 locally.

| #224 lines | Use in this proof |
| --- | --- |
| 2–97, 115–122 | [Definitions](src/triple_reflexive_reversal.miz#L2) retain the identity on all objects, union, square bound, order laws, empty probes and flip predicate. The theorem requires admissibility three times and matches each other support to $R$. |
| 129–340, 431–456 | [Completion](src/triple_reflexive_reversal.miz#L178) decodes identity steps, composes original edges and preserves both proper directions. [Three instances](src/triple_reflexive_reversal.miz#L524) give the partial orders, edge tests and antisymmetry used below. |
| 342–422 | [Probe](src/triple_reflexive_reversal.miz#L395) derives support agreement for $R,S$ and $R,T$ from the two empty tests. [Local](src/triple_reflexive_reversal.miz#L634) transfers it to the completions and derives agreement for $Q,W$. |
| 605–682 | [LossPQ, LossPW and LossQW](src/triple_reflexive_reversal.miz#L724) apply the single-direction argument after completion. Each expands intersection membership on both slots. The first two feed the union criterion and all three feed the count. |
| 729–833 | [Sufficiency](src/triple_reflexive_reversal.miz#L846) handles loops separately. The square bound on $P$ bounds $H$, and $K$ lies in $H$. [Rows and Members](src/triple_reflexive_reversal.miz#L924) lift the edge test to arbitrary objects for extensionality. |

## Why the third comparison matters

[Common](src/triple_reflexive_reversal.miz#L737) uses antisymmetry of
$P$. When both binary meets involving $P$ compare the pair they use
the same direction, so the triple retains it. Conversely every triple
edge lies in both meets. Applying the binary loss tests gives the union.
[Unique and Count](src/triple_reflexive_reversal.miz#L762) use the six
direction bits. A disagreement forces a two-to-one split, so exactly
the two comparisons involving the minority lose the pair.

[Survival](src/triple_reflexive_reversal.miz#L783) translates the union
criterion into the pointwise implication $C_H\Rightarrow C_K$ iff
$F_{PW}\Rightarrow F_{PQ}$. Equality gives survival immediately.
Conversely a surviving $H$ edge cannot reappear backwards because
$K\subseteq H\subseteq P$ and $P$ is antisymmetric. Every loop of $H$
already lies in $W$. Thus the implication suffices for equality of the
actual sets.

The proof has no finiteness hypothesis. A separate enumeration on
labelled carriers of sizes zero through four checked 3,671 inputs and
17,517 ordered triples of completions, grouping inputs only after
checking that loop choices preserve the proper edges. This candidate
remains subject to independent saved-evidence review.
