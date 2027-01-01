# COW3 · When sharing an output is transitive

[SharingTransitivity](src/sharing_transitivity.miz#L113) is an original
Base draft. It passed its sole isolated comparison. Independent review
and formal admission remain pending.

## Point statement

Fix supplied sets $R,A,B,S$ with $S\subseteq A$ and fix $x\in S$.
Write $xRb$ for `ordered_pair(x,b) in R`. Only outputs in $B$ count.
Use the point tests

$$
W(u,v,b) \iff b\in B\land uRb\land vRb,
\qquad H(u,v) \iff \exists b\ W(u,v,b).
$$

Call $b$ shared at $x$ in $S$ if $W(x,y,b)$ for some $y\in S$ with
$y\ne x$. Transitivity through $x$ means

$$
T_x \iff \forall y,z\in S\quad H(y,x)\land H(x,z)\Rightarrow H(y,z).
$$

There are two hypotheses.

* **Q.** Each pair of distinct inputs in $A$ has at most one common
  output in $B$. The proof only uses pairs from $x$ to another member
  of $S$. One can take $A=S$.
* **Local six-edge exclusion.** For pairwise distinct $x,y,z\in S$
  and pairwise distinct $b,c,d\in B$, the three tests $W(x,y,b)$,
  $W(x,z,c)$ and $W(y,z,d)$ cannot all hold. These are the six edges
  along $x,b,y,d,z,c,x$. Extra edges do not matter. Distinctness is
  separate on each side, and the carriers may overlap.

[Two different shared outputs force a failure](src/sharing_transitivity.miz#L174).
Given $W(x,y,b)$ and $W(x,z,c)$ with $y,z\in S$ both different from $x$
and $b\ne c$, the conclusion is

$$
y\ne z,\qquad H(y,x)\land H(x,z)\land\neg H(y,z).
$$

Indeed, $y=z$ would violate Q on $x,y$. If $d$ joined $y,z$, then
$d=b$ would give $x,z$ both $b,c$, while $d=c$ would give $x,y$ both
$b,c$. Q rules out each coincidence. Every other $d$ completes the
forbidden six edges. The argument [rules out every closing witness](src/sharing_transitivity.miz#L225)
without assuming the third link.

Consequently **$T_x$ holds iff at most one output is shared at $x$ in
$S$**. [Necessity](src/sharing_transitivity.miz#L301) follows from the
failure above. [For sufficiency](src/sharing_transitivity.miz#L338),
if either endpoint equals $x$, the other link already gives the conclusion.
Otherwise both witnesses are shared at $x$, so they agree and join the
endpoints. This direction also works when $y=z$ and needs neither Q nor
exclusion.

## When the full row counts

[The covered-row clause](src/sharing_transitivity.miz#L427) assumes

$$
\forall b\in B\quad xRb\Rightarrow
  \exists y\in S\quad y\ne x\land yRb.
$$

Then $T_x$ holds iff the row of $x$ in $B$ has **at most one** output.
The second source may depend on $b$. Applying this point statement at
each $x\in S$ gives the regional equivalence when every occupied column
has at least two inputs in $S$, with Q and exclusion as above. This is
a consequence of the point theorem. No set representing $H$, family of
rows or choice of simultaneous witnesses is required.

$H$ is symmetric. Its diagonal at $x$ holds exactly when $x$ reaches
some member of $B$. An empty row satisfies $T_x$ and the coverage condition
vacuously. Reflexivity on all of $S$ requires every row there to be
occupied. Under that extra premise single-valued rows have exactly one
output.

| Rows in order $x,y,z$ | What the example checks |
| --- | --- |
| $\{p,q\},\{p\},\{q\}$ | On all three inputs coverage holds, and $y,x,z$ witnesses failure. Restrict to $S=\{x,y\}$ and sharing is transitive. The second source of $q$ lies outside $S$, so the full-row inverse fails there. |
| $\{p,q\},\{p,r\},\{q,r\}$ | Q and coverage hold. All inputs share pairwise, but the six edges allow two shared outputs at $x$. |
| $\{p,q\},\{p,q\},\{p\}$ | Only two outputs occur, so six edges are excluded. Q fails. Even distinct endpoints $y,z$ can close a path with different witnesses. |

In the first example allowing $x$ itself as the second source of $q$
on the restricted region would give the same false inverse. Outputs
outside $B$ never enter any of the tests.

## Selection and exclusions

* [Base #150, N2/N3](https://github.com/aabaa/mizar-evo-base/blob/5f93988fa28d9a2892c944f4beccace233f8d0ac/foundation/n2_n3_common_output.md)
  gives the endpoint-existence test for different path witnesses,
  single-valuedness as a sufficient condition, and the square exclusion
  behind Q. COW3 decides when an endpoint witness is impossible and
  isolates exactly which values count for the converse. The diagonal,
  symmetry, Q and row sufficiency receive no separate credit.
* The unmerged COW1/2 draft classifies witnesses on an existing triangle
  and gives an output for a supplied anchored clique. The obstruction
  is related to COW1 by contraposition. COW3 derives it directly from
  the edges and proves the criterion for all paths through one input,
  including rows with private values. No earlier module or theorem is
  consumed. B76/B79 use rectangle completion. The restricted first
  example already violates completion with $yRp,xRp,xRq$ and no $yRq$.
* **COW4 excluded.** Consider distinct outputs $b,c$ with at least two
  distinct inputs each in $S$. If every cross pair shares an output,
  the two columns together form a clique, even if they intersect.
  With Q and six-edge exclusion on $S$, COW2 supplies one covering
  output. Q on two anchors in each column forces it to equal both
  $b$ and $c$. Equivalently, fix the two $b$-anchors and use the
  triangle argument on each other point of the $c$-column. This is a
  specialization. With Q alone take four inputs and a different output
  for each unordered pair, incident just with that pair. The columns
  for pairs $12$ and $34$ are cross complete, so no contradiction follows.
* The static screen covered 835 saved statement records under 657 names.
  Legacy coverage is partial. OBS1–3 retain their saved
  `kernel.theorem.unproved` STOP. No edit or attribution comparison
  was reopened. COW3 qualified, so the conditional GAP1/2 fallback
  was unused.

## Verification record

The isolated seven files were the workspace manifest and lockfile,
Foundation manifest, `lib.rs`, [relations](src/relations.miz),
[subset](src/subset.miz) and the [one new root](src/sharing_transitivity.miz).
The root uses ordered pairs and applies `SubsetDef` to move from $S$ to $A$.
Static checks matched the six support files, processor binary, checker
and kernel source identities. All 88 justifications used at most six
atoms in the static check, including 15 universal instances, seven
bounded inferences, seven equality substitutions and 59 Boolean steps.

One `mizar verify --locked --offline --message-format json` comparison
returned exit 0, JSON success and empty stderr. All seven inputs and
the executable retained their hashes. No replay, new dependency, axiom,
Kernel, TCB or pin change.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Module | `64c73b16fbef20a4d55be2f26f4dbdc77f4103756b699fd4df659e5798c1bea1` |
| Raw stdout | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

A separate finite check enumerated 74,963 relations with both sizes
from 0 through 4. For the 23,327 satisfying Q it examined every region
and center. Of 690,999 cases, 675,621 satisfied local exclusion. These
included 32,814 failures of transitivity through the center, 75,612
ordered pairs of arms with different outputs, 78,453 empty center rows
and 247,617 covered center rows. All checks passed, including the global
equivalence on 46,507 covered regions satisfying exclusion.
