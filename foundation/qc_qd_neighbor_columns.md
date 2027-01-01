# Q-C and Q-D · Columns through a point

[NeighborColumns](src/neighbor_columns.miz#L125) is an original Base draft.
Its first isolated verification passed. Independent review and formal
admission remain pending.

Fix supplied sets $R,A,B,S$ with $S\subseteq A$ and a point $m\in S$.
Write $xRb$ for `ordered_pair(x,b) in R`. Only outputs in $B$ count.
Let $H(x,y)$ mean that $x,y$ reach a common output in $B$.
**Q** says distinct inputs in $A$ have at most one such output.

Use two point predicates, with no set of neighbors or classes required.

* $N(x)$ means $x\in S$, $x\ne m$ and $H(m,x)$.
* $P_b(x)$ means $x\in S$, $x\ne m$, $b\in B$, $mRb$ and $xRb$.
  This is the part of the $b$-column through $m$ left after removing $m$.

Thus each neighbor lies on exactly one column through $m$, by existence
in $H$ and uniqueness in Q. Two distinct columns through $m$ intersect in
$S$ only at $m$. A second point would share both outputs with $m$.

## Q-C · Which neighbors form a class?

Exclude the six edges along $m,b,x,d,y,c,m$ for pairwise distinct
$m,x,y\in S$ and pairwise distinct $b,c,d\in B$. The exclusion is local
to $m$. Extra edges are allowed and the two carriers may overlap.

For $P_b(x)$ and $P_c(y)$, the [column test](src/neighbor_columns.miz#L497)
gives

$$
H(x,y) \iff b=c.
$$

Equal outputs supply a witness even for $x=y$. With distinct outputs,
a witness would close the excluded walk by Q-D below. Consequently,
for **each** $P_b(x)$ and **every** object $y$ the
[pointwise class test](src/neighbor_columns.miz#L554) is

$$
N(y)\land H(x,y) \iff P_b(y).
$$

For the forward direction take the output $c$ joining $y$ to $m$ and
apply the column test. For the reverse use $b$ on both links.

[Every neighbor](src/neighbor_columns.miz#L618) has such a class and
satisfies $H(x,x)$, witnessed by its own output. Sharing is symmetric
by reversing the two edges. For [transitivity](src/neighbor_columns.miz#L672)
take just the output of the middle neighbor $y$. Both ends of a path
$x,y,z$ among neighbors lie on that column by the class test, so they
share its output. This proves equivalence on the neighbors.

A column represents a class **only when it has another input in $S$**
besides $m$. A private output leaves an empty column after removing $m$.
With no neighbors the laws hold vacuously. An empty row anywhere has
no diagonal link. The class test asserts no general occupancy.

## Q-D · Which pairs close, and through which output?

Keep Q and allow six edges. Fix distinct columns $b,c$ through $m$.
For $P_b(x)$ and $P_c(y)$, Q prevents $x$ from reaching $c$ and $y$
from reaching $b$. Hence $x\ne y$. For any $d\in B$,

$$
xRd\land yRd \iff m,b,x,d,y,c,m\text{ is an alternating six-edge walk}.
$$

Indeed, [every closing link](src/neighbor_columns.miz#L287) has
$d\ne b,c$ by the two missing edges. In reverse the walk gives the
link directly. Thus exactly the crossing pairs satisfying $H$ close.

[Compare two closures](src/neighbor_columns.miz#L357), one for $(x,y)$
through $d$ and another for $(u,v)$ through $e$, with the same $m,b,c$
in the same order. Then

$$
d=e \iff (x=u\land y=v).
$$

Q on $x,y$ gives uniqueness of the closing witness. Conversely, a fixed
$d$ recovers $x$ at the intersection of columns $b,d$ and $y$ at that
of $c,d$. Each intersection has at most one input by
[Q applied to two possible inputs](src/neighbor_columns.miz#L177).
A closing output can therefore identify a pair even when several pairs
between the two columns close. Existence for all crossing pairs is not
assumed.

For example, take the following rows. All four crossing pairs close.
The two subscripts on a closing output record the two endpoints.

| Input | Outputs |
| --- | --- |
| $m$ | $b,c$ |
| $x_1$ | $b,d_{11},d_{12}$ |
| $x_2$ | $b,d_{21},d_{22}$ |
| $y_1$ | $c,d_{11},d_{21}$ |
| $y_2$ | $c,d_{12},d_{22}$ |

## Boundaries and comparison

* With rows $\{b,c\},\{b\},\{c\}$ at $m,x,y$, sharing is transitive
  among the neighbors even though the path through $m$ fails to close.
  [Base #153 at 723f98a](https://github.com/aabaa/mizar-evo-base/blob/723f98a8cb4e48d411ea01c367ea731a2eb107c1/foundation/src/sharing_transitivity.miz#L113)
  already proves cross-column separation and characterizes transitivity
  **through** the center, including a covered-row criterion. Q-C uses
  the separation as a known mathematical observation. The downstream
  result identifies every class **among** neighbors, allowing multiple
  classes through a single center.
* Without Q, rows $\{b,c\},\{b,c\},\{c\}$ allow a crossing link
  through $c$ with only two outputs. Without exclusion, take
  $\{b,c\},\{b,d\},\{c,d\},\{b\}$ at $m,x,y,z$. Q holds, but $z,x,y$
  violates transitivity among the neighbors.
* [COW1](https://github.com/aabaa/mizar-evo-base/blob/5448db961f413356197e8293045e418f085a7b4f/foundation/src/output_cliques.miz#L128)
  classifies a given sharing triangle. The single-walk implication and
  Q on one pair receive no separate credit. Q-D compares **different**
  pairs for fixed columns and recovers both endpoints from one output.
  No anchored clique, extension or maximality result is used. The Q-A/B
  STOP remains closed. The prior comparisons supply no import evidence.
  No earlier proof was copied, imported or rerun.

## Verification record

The isolated workspace contained only `Cargo.toml`, `Cargo.lock`,
`foundation/Cargo.toml` and four files under `foundation/src` —
`lib.rs`, `relations.miz`, `subset.miz` and `neighbor_columns.miz`.
The first six match Base. The new root imports only relations and subset.
The static check counted 124 justifications, 15 at the six-atom limit.
The sole `mizar verify --locked --offline --message-format json` run
returned exit 0, JSON success and empty stderr. The seven input hashes
and the executable hash were unchanged. No dependency, axiom, kernel,
TCB or pin changes.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| New root | `3260731814d61f1ad27b3d81b6597e4b6bd56a1863357d77e7fb2d90ec9d16bc` |
| Raw stdout | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

A finite check enumerated all 74,963 relations with both sizes from
zero through four. For the 23,327 satisfying Q it compared walks found
by column intersections with links found by row intersections in
690,999 choices of region and center. Of 114,528 ordered crossings,
31,716 closed. The 675,621 cases satisfying local exclusion included
329,334 empty neighborhoods. All class and equivalence checks passed.
The four-pair example above was checked separately.
