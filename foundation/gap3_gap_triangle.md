# GAP3 · Three domains at one output

[GapTriangle](src/gap_triangle.miz#L56) fixes a relation $R$, three supplied
domains $X,Y,Z$ and one output $y$. A source in $U$ is an input $u$ with
$u\in U$ and $uRy$. Write $H_U$ for existence of such a source and $C_{UV}$
for existence of a **single** source belonging to both $U$ and $V$.
The image gap at $y$ is $G_{UV}=H_U\land H_V\land\neg C_{UV}$.

Assume $G_{XY}$ and $G_{YZ}$. The first supplies $H_X$, the second
supplies $H_Z$, and both supply $H_Y$. Thus the [endpoint test](src/gap_triangle.miz#L75) is

$$
G_{XZ}\iff \neg C_{XZ}.
$$

## Why transitivity fails

Consider the following membership and edge data. These are all the inputs
in the three domains.

| Input | In X | In Y | In Z | Reaches y |
| --- | --- | --- | --- | --- |
| a | yes | no | yes | yes |
| b | no | yes | no | yes |
| c | no | no | yes | no |

Both adjacent pairs have gaps. The same input $a$ witnesses both endpoint
hits, so $G_{XZ}$ fails. The domains are distinct. Even if $c$ also reaches
$y$, the common witness $a$ persists. One can then pick three distinct
witnesses $a,b,c$ while the endpoint gap still fails.

## What three gaps force

For any two domains with a gap, [equal witnesses](src/gap_triangle.miz#L81)
would supply the forbidden common source. Apply this to $XY,YZ,XZ$.
[Every choice](src/gap_triangle.miz#L112) of sources $a,b,c$ from $X,Y,Z$
respectively is then pairwise distinct. Conversely, if $C_{XZ}$ holds,
choosing its witness for both endpoints and any $Y$ witness gives a
repetition. This explains why checking just one choice can miss the obstruction.

[The existence proof](src/gap_triangle.miz#L145) opens the three hits
and exhibits that very triple. The [two-source bound](src/gap_triangle.miz#L50)
says that any three inputs reaching $y$ include a repetition. The triple
contradicts it. Hence under this bound the two adjacent gaps force a
shared endpoint source. Three sources suffice for all three gaps if each
reaches $y$ and belongs exclusively to its respective domain.

## Prior statements checked before comparison

The endpoint equivalence is a direct consequence of the definition.
It received no separate comparison. The combined result relates three
simultaneous witness choices to a bound on the number of inputs at one output.

- [#149, ImageGapCompletion](https://github.com/aabaa/mizar-evo-base/pull/149)
  varies optional edges for a fixed pair of domains to match requested
  gap bits. Its saved source matches Git object `67530de:foundation/src/image_gap.miz`.
- GAP1/2 studies how changing membership of one input affects a pair of
  domains. GAP3 uses three independently supplied domains and no edits.
  GAP1/2 was checked only as a parallel result.
- OBS1–3 remains stopped with `kernel.theorem.unproved`. Its increments,
  order of attribution and recovery of two named sources from joint deletion
  are absent here. The bound quantifies over arbitrary inputs at $y$.
- COW1/2 compares outputs witnessing positive links between pairs of inputs
  under a uniqueness hypothesis. Here gaps exclude shared inputs at one
  fixed output. No uniqueness or clique hypothesis is needed.

The local screen included 837 saved statement records under 659 names.
Legacy coverage is partial. No global novelty or formal admission is claimed.

## Local verification

One isolated locked, offline comparison returned exit 0, JSON success
and empty stderr. The seven inputs were the workspace and Foundation
manifests, lockfile, Foundation library root, unchanged `relations` and
`subset` leaves, and `gap_triangle.miz`. All hashes were stable. The static
check counted 32 justifications, five at the six-atom limit. No earlier
comparison ran. The root introduces only point predicates and one theorem.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Source | `e40e7717102a33f8925c27f4229cc9d24c7249eff80145519f7a221ca1322c51` |

An independent finite check covered all choices of $X,Y,Z$ and the
column at $y$ on carriers of sizes 0 through 6. Of 17,895,697 cases,
809,634 had both adjacent gaps. Exactly 146,748 had all three gaps and
662,886 had a shared endpoint source. All 133,938 adjacent-gap cases
with at most two sources fell in the latter group.
