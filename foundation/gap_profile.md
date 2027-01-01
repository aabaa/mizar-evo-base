# What distinct singleton-pair gaps reveal

[SingletonPairProfile](src/gap_profile.miz#L33) is an original pointwise
comparison. Fix an output $y$ and write $T(x,y)$ for
`ordered_pair(x,y) in T`. The [gap bit](src/gap_profile.miz#L10) is

$$
G_T(a,b;y) \iff a\ne b \land T(a,y) \land T(b,y).
$$

For distinct singleton inputs the two hits cannot have a common source.
For equal inputs any hit is common, so the diagonal is always false.
The profile records **which pairs** give a gap, with $y$ fixed throughout.

The profiles of $R$ and $S$ agree at $y$ exactly in these two cases.

* **Both columns have at most one source.** Within each relation, any
  two inputs reaching $y$ must coincide. All bits are false.
* **Both columns have at least two sources and agree at every input.**
  Each has two distinct witnesses, and $R(x,y)\iff S(x,y)$ for every $x$.

The condition applies independently at every output. For example, let
$a,b,c$ be distinct. The table lists all sources and suppresses the
reverse orientation of each pair.

| Output | Sources in R | Sources in S | Positive pairs in both |
| --- | --- | --- | --- |
| $p$ | none | $a$ | none |
| $q$ | $a$ | $b$ | none |
| $r$ | $b,c$ | $b,c$ | $(b,c)$ |

All profiles agree. Adding $a$ to the last column of $S$ creates the
distinguishing pair $(a,b)$ at $r$ even though $(b,c)$ stays positive.

## Witness argument

Suppose the profiles agree. If either relation gives a positive bit
at $(a,b)$, [use that very pair twice](src/gap_profile.miz#L52).
It witnesses both lower bounds. In particular $a$ reaches $y$ in
both relations. For each of $T=R,S$ the [recovery rule](src/gap_profile.miz#L76) is

$$
T(x,y) \iff x=a \lor G_T(x,a;y).
$$

The original pair settles $x=a$. For every other $x$ the second edge
of the test is already known, so the bit reads the first edge. This
recovers all edges, including those outside the original pair.

Thus if the second case fails, [every bit vanishes](src/gap_profile.miz#L105).
Two sources in either column must be equal, giving the first case.
Conversely, [two such upper bounds](src/gap_profile.miz#L144) make
every test false on both sides. [Edge agreement](src/gap_profile.miz#L173)
makes both factors of each test agree. The argument uses arbitrary
sets as edge predicates and needs no domain bound, image set, or
cardinality operation. It makes no claim about non-pair members.

## Prior results checked before comparison

* `RelationFiber` at `e419910`, W09 and JX05 read individual edges
  through ordinary singleton images. They distinguish the first two
  rows of the example. `PairSquareDetermination` retains the edges in
  each square. `ProductSquareCancellation` can use the diagonal.
* `KeyFiberReindexing` restores one graph after a key image and pullback
  when rows are constant on each key fiber. N5 asks which observed outputs
  separate rows by differing bits. Their first comparisons stopped.
  The proof here uses neither a key nor a separating family. The stopped
  OBS1–3 attribution and deletion arguments supply no premise either.
* [#149](https://github.com/aabaa/mizar-evo-base/pull/149) at `67530de`
  completes hidden edges for a prescribed gap on two fixed domains.
  GAP1/2 edits the domains and GAP3 compares three domains of one graph.
  N2/3 studies common outputs of one graph. Here both graphs stay fixed
  as the distinct input pair varies. OBS6 exchanges ordinary hit values
  on replacement. At $q$ exchanging $a$ for $b$ with empty background
  gives a strict swap despite identical gap profiles.
* The local screen covered 840 statement records under 662 names.
  MML `0e64f826e2dcbb65e77d1e387c0e2f1c4431e46e` supplied 82 native
  sources, 53 reports and the first-100 index. Nearby material includes
  RELAT_1 image tests, RELSET_1 projections, RELAT_2 diagonal deletion
  and FUNCT_1 image and injectivity laws. Legacy coverage was partial.
  No identical result, direct specialization or STOP dependency was found
  in the reviewed material.

## Evidence

The single isolated `mizar verify --locked --offline --message-format json`
comparison exited 0 with success and empty stderr. This is comparison
evidence only. Formal admission remains pending.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Source | `e1660e1eba7435c32e3c9e0f2df88ec77b59354652825dd7440ba0e1f5a08495` |
| Raw stdout | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

The package comprised the two manifests, lockfile, `foundation/src/lib.rs`,
the existing `relations` and `subset` leaves, and the single `gap_profile`
root. All seven hashes and the executable hash were unchanged. The static
count for all 30 justifications was at most six atoms. No replay or change
to dependencies, axioms, Kernel, TCB or pins.

An independent finite check computed hits and common hits on actual
singletons. All 1,398,101 ordered column pairs for input sizes 0 through
10 passed. Of these, 506 pairs had two small columns, including 440
unequal pairs, and 1,981 had equal columns with at least two sources.
Every other pair had a distinguishing test. The check also exercised
37,886 positive ordered pairs as recovery witnesses.
