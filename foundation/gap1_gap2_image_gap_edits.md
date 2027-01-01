# GAP1–2 · Editing the inputs of an image gap

[ImageGapEdits](src/image_gap_edits.miz#L54) fixes a relation $R$ and
tests one output $y$. Write $xRy$ for `ordered_pair(x,y) in R`.
A hit $H_X$ means some $x$ in $X$ satisfies $xRy$. A common hit $C$
requires **the same** $x$ to belong to both $X$ and $Y$ and satisfy $xRy$.
The original gap is $G=H_X\land H_Y\land\neg C$. The inputs can overlap.

| Edit | Event at $y$ | Necessary and sufficient condition |
| --- | --- | --- |
| Remove $a$ from both, given $G$ | Gap disappears | $a$ is the sole source in $X$ or the sole source in $Y$ |
| Add $a$ to both | Gap after the edit | $G\land\neg aRy$ |
| Add $a$ to $X$ | New gap | $\neg H_X\land H_Y\land aRy\land a\notin Y$ |
| Add $a$ to $X$ | Gap closes through a new common source | $G\land aRy\land a\in Y\land a\notin X$ |

## Why the witnesses suffice

[Removal](src/image_gap_edits.miz#L81) filters all three witness tests
by $x\ne a$. A surviving common witness would already have been common.
Given a gap, each side starts with a witness. If none remains on one
side, its original witness must equal $a$. Thus $a$ belongs to that side,
reaches $y$, and lies outside the other side. Conversely, deleting this
sole source destroys the hit. The two loss cases are mutually exclusive.

The premise matters. Suppose distinct $a,b,c$ all reach $y$, with
$X=\{a,b\}$ and $Y=\{a,c\}$. Removing $a$ exposes a gap at $y$.
There was no gap before deletion.

[Addition](src/image_gap_edits.miz#L171) splits a witness into an old
source or $a$. Adding to both changes the common test to $C\lor aRy$.
An edge therefore closes every old gap at that output. Without an edge
all three tests stay unchanged. Neither case creates a gap.

Adding only to $X$ changes the common test to $C\lor(a\in Y\land aRy)$.
A new gap requires the first hit in $X$, since an old common hit persists
and the $Y$ test stays fixed. A miss in $X$ already excludes $C$. The new
source must therefore reach $y$ from outside $Y$. In the reverse change,
both old hits persist, so only a new common witness can close the gap.
It must be $a$, already in $Y$ and necessarily outside the old $X$.

## Prior obligations screened before comparison

* [#149, ImageGapCompletion](https://github.com/aabaa/mizar-evo-base/pull/149)
  supplies the gap test. Its actual statement chooses one completion $K$
  for $H,B,X,Y,D$ before the fixed edges $R$ and competitor $T$ are given.
  At each output it preserves a competitor's match with the requested
  gap bit. It varies edges with fixed input domains. Here the edges stay
  fixed, and an existing source can become common solely by changing
  membership. The saved comparison source matched the archived source
  and local Git object at `67530de:foundation/src/image_gap.miz` byte for byte.
* OBS1–3 stopped with `kernel.theorem.unproved` and no failing line.
  Two single extensions of one background can encode a credit switch
  as a gap. Two single deletions can encode a joint loss the same way.
  These special cases receive no separate comparison. The present proof
  tracks one source in two arbitrary domains. It needs no nested gains,
  order comparison, exact two-source recovery or uniqueness bound.
* W11 was excluded because the stopped B89 already states the equivalence
  between reflection of image inclusion and an exclusive output for each
  input. Here a sole source on one side always has competition on the
  other. For example, take $X=\{a\}$ and $Y=\{b,c\}$ with three distinct
  inputs reaching only $y$. Deleting $a$ closes the gap even though no
  input has a private output and there are three sources. The single-side
  replacement argument in B92 and N4 receives no separate comparison.

## Local evidence

One locked, offline JSON verification of the combined theorem exited 0
with success, null error and empty stderr. The isolated closure contained
the two Cargo manifests, lockfile, `foundation/src/lib.rs`, the unchanged
`relations` and `subset` leaves, and the new root. Both imports connect
the fixed closure. Only ordered pairs and point predicates are needed.
All seven files and the executable retained their hashes. The static
count over 24 justifications peaked at six atoms. No prior result was
imported or replayed. Formal admission remains pending.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Source | `f621291491a6d661d0e68e740f265d1eb07cc3460dea03c15c296ef7f6b2332c` |
| Raw stdout | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

An independent finite check edited the domains directly for all $X,Y$,
source columns and marked points on carriers of sizes 1 through 6.
All 1,754,760 cases agreed. Among 263,520 old gaps, deletion destroyed
31,660 through each side and adding to both retained 114,400.
Adding only to $X$ created 31,660 gaps and closed 60,260.
