# Y22 · When a map fills an equivalence class

[ClassImageLifting](src/class_image_lifting.miz#L67) is an original Base
candidate. Let $R$ and $S$ be equivalences on $A$ and $B$. Let $H$ be
the graph of a total map $h:A\to B$ such that $xRz$ implies $h(x)S h(z)$.
Fix $x\in A$ and write $u=h(x)$ and $I=h[R[x]]$.

The following conditions are equivalent at this particular $x$.

1. $I=S[u]$.
2. For every $y\in B$ with $uSy$, some $z\in A$ satisfies both $xRz$ and $h(z)=y$.
3. $I$ is forward closed under $S$. Whenever $v\in I$ and $vSy$, we have $y\in I$.

The theorem compares membership throughout $B$, which contains both
sides by the graph and relation bounds. The test for $y\in I$ is
$\exists z\in A\ (xRz\land zHy)$. Thus the proof needs neither a
class constructor nor a quotient. The graph clauses supply a unique
$u\in B$ for every $x\in A$. Quantifying over these points gives the
global criterion, including the empty source.

## Proof

- **2 implies 1.** If $y\in I$, preservation applied at the witness $z$
  gives $uSy$. Lifting supplies the reverse inclusion.
- **1 implies 3.** If $v\in I$ and $vSy$, equality gives $uSv$.
  Transitivity gives $uSy$, so equality puts $y$ in $I$.
- **3 implies 2.** Reflexivity gives $xRx$, so $x$ witnesses $u\in I$.
  Closure along $uSy$ puts $y$ in $I$, yielding the required witness.

The identity on $\{0,1,2\}$ with $R$ equality and $S$ having blocks
$\{0\}$ and $\{1,2\}$ preserves edges and is onto. The test succeeds
at $0$ and fails at $1$ because the only preimage of $2$ lies outside
$R[1]$. This separates the local criterion from global lifting.

## Selection and overlap

**Y18 was excluded before comparison.** Y17's
`EquivalenceRowCriterion` already gives $xRy\Rightarrow R[x]=R[y]$.
The stopped B90 `PrincipalDownsetComparison` also specializes to this
test since symmetry identifies the principal downset and row, and
makes mutual comparison equivalent to a single edge. For refinement,
B109's `EquivalenceOrder` compares upper saturations of every singleton.
At $a\in A$ its first test uses $\{x\in A:xEa\}=E[a]$ by symmetry,
and likewise for $F$. It is exactly $E\subseteq F$ iff every
$E[a]\subseteq F[a]$. None of these results is imported.

**Y22.** The private equivalence clauses match B109. The graph,
preservation and lift clauses match B122, including argument order.
B122's `ClosedImageByLifting` assumes lifting at **all** points and
transports an arbitrary closed set. Here one class image alone can
certify lifting from its specified point. B114 lifts intervals,
B110 uses fibers of a single map, and `ImageRowClass` detects essential
row classes by deletion. None gives this local equivalence.

The local screen covered 555 distinct theorem names in Base Git objects,
saved statements, stopped drafts and available MML sources. B88 and
B89 concern a row preorder and reflection of inclusion. W11 overlaps
B89. W14 compares images of a meet under a common input, W24 concerns
precomposition, and W25, W26 and W30–32 concern order bounds, cuts or
antichains. W01 and W30's unavailable set operations are unnecessary.
Y13/Y15's stopped small restrictions are unrelated. No stopped input
was run.

The legacy screen included pair membership, singleton images
`R.:{x}`, `Class`, `EqClass`, direct images and refinement notation.
The available EQREL_1 reports describe T42's partition representatives,
T46's stopped image bound (also FUNCT_1 T113), and T57's composite
fiber inclusion. These do not test lifting through a specified source
class. The full EQREL_1 article was unavailable locally. No global
novelty, legacy coverage or formal admission is claimed.

## Comparison evidence

One isolated `mizar verify --locked --offline --message-format json`
comparison used Base `966bd357269e7e20ad62211fa444f634ef034749` and the
prebuilt processor `b909a5faba5cb31877c17e0d6f6359db3972eb55` with its
unchanged six-atom limit. It exited 0 with JSON success and empty
stderr. All seven input digests and the executable digest matched
afterward. This is a package-level result for a single new theorem.

Separately, enumeration on labeled carriers of sizes zero through four
checked all 70,422 combinations of two equivalences and a total map.
The 31,268 preserving combinations yielded 120,650 source points.
All three tests agreed at each point. Of those combinations, 12,630
had both a point satisfying the tests and one failing them.
