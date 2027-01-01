# Y17 · Recovering a relation from its rows

Write $xRy$ for membership of the ordered pair in $R$. Row equality
$R[x]=R[y]$ means $xRz \iff yRz$ for every object $z$, including
columns outside any specified carrier. Both statements expand this test.
The [proofs](src/equivalence_rows.miz) use only [relations](src/relations.miz)
and [subset](src/subset.miz). All abbreviations are private.

## Recovery without reflexivity

[EdgeRowRecovery](src/equivalence_rows.miz#L27) characterizes arbitrary
sets $R$ whose rows agree along every edge. This condition is equivalent
to the following identity for every $x,y$.

$$
xRy \quad\Longleftrightarrow\quad y\in\operatorname{rng} R
  \;\land\; R[x]=R[y].
$$

If $aRy$, equality of the rows at $a$ and $y$ gives $yRy$ by testing
column $y$. Hence every target in the range has a loop. Now equality of
the rows at $x$ and $y$ transfers that loop to $xRy$. The other direction
uses $x$ itself as a range witness. Conversely, the identity immediately
forces equal rows along every edge.

The range guard matters. Equal empty rows alone cannot witness an edge.
Nonpair members of $R$ have no effect on either test.

## Reconstruction on a carrier

[EquivalenceRowCriterion](src/equivalence_rows.miz#L172) proves the
equivalence of three conditions for $R\subseteq A\times A$.

1. $R$ is reflexive on $A$, symmetric and transitive.
2. For all objects $x,y$, one has $xRy$ exactly when $x,y\in A$ and
   $R[x]=R[y]$.
3. $R$ is reflexive on $A$ and $xRy$ implies $R[x]\subseteq R[y]$.

[From 1 to 2](src/equivalence_rows.miz#L211), use symmetry and
transitivity to transfer each column in both directions along an edge.
Apply the first theorem. Every point of $A$ is in the range by its loop,
and the square bound supplies both endpoint guards.

[From 2 to 3](src/equivalence_rows.miz#L298), compare a row with itself
to get its loop. Along an edge the rows agree, so inclusion follows.

[From 3 to 1](src/equivalence_rows.miz#L339), test inclusion at column
$x$ to transfer $xRx$ across $xRy$, giving $yRx$. Given $xRy$ and $yRz$,
use inclusion along the reversed edge $yRx$ at column $z$ to obtain $xRz$.
Thus equality along edges is more than sufficient in the presence of
reflexivity. The proof also covers $A=\varnothing$.

## Scope of the local comparison

The local screen covered 418 theorem names across Base Git objects,
saved statements and sources, including stopped drafts. It also checked
legacy pair, projection, intersection, restriction, singleton image and
class notation in available sources and records. The local EQREL_1
index and reports do not contain the full article. No claim of global
novelty or MML coverage is made.

- **Y09 was screened out before comparison.** B37 `CommonPartialMap`
  already proves greatestness of $H=F\cap G$ and identifies both
  restrictions on the agreement domain. In `RestrictedRangeMatching`
  (Base blob `1c4bb1a506b1e5b5af003be427b651cebe788425`), take
  $(R,S,A,B)=(F,H,A,\operatorname{rng}G)$. Since $H\subseteq F$ the
  range premise holds. Since $H\subseteq G$ and the inputs lie in $A$,
  restricting $H$ to $A\times\operatorname{rng}G$ leaves it unchanged.
  The resulting equality holds exactly when each common output has
  one input witnessing both edges. The legacy XTUPLE_0 projection
  inclusion alone gives only the automatic direction. M07 tests all
  pairs of outputs and W14 varies the input subset. W24's stopped
  precomposition problem and Y01's product comparisons were excluded.
- **Y17 overlap.** B74 constructs a separate equivalence by comparing
  arbitrary rows. B75 studies composition and B76 compares overlapping
  rows under rectangle completion. B88–90 remain stopped. In particular
  B90's downset equality statement specializes to the familiar class
  test under symmetry. The new obligations are recovery with the range
  guard and reconstruction of the original square relation from a
  one-sided condition. B99 and B107–109 assume equivalence. M01 and
  stopped M02–03 study extensions of relations. No prior proof or
  stopped obligation was run.

One isolated, locked offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` used the fixed prebuilt
`b909a5faba5cb31877c17e0d6f6359db3972eb55` with the six-atom limit.
It returned exit 0, JSON success and empty stderr. All seven input
digests and the executable digest were unchanged. The result is
aggregate comparison evidence, pending independent review and admission.

A separate finite check covered all 66,067 relations on labeled carriers
of sizes zero through four, testing the endpoint guards with an extra
outside point. Of the 229 relations with equal rows along edges, 205
lacked reflexivity on the carrier and 24 were equivalences.
