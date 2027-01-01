# G-F · When deleting one input from both domains creates a gap

[TwoSidedDeletionCreatesGap](src/gap_creation.miz#L67) is an original
pointwise result. Fix arbitrary sets $R,X,Y$ and objects $a,y$. Write
$xRy$ for `ordered_pair(x,y) in R`. A hit from $D$ means some $x\in D$
satisfies $xRy$. A gap at $y$ means that both domains hit $y$ but no
single reaching input belongs to both. Keep $R$ fixed. After deletion,
membership on each side means $x\in D\land x\ne a$.

A **new gap** means a gap after deletion and no gap before it. This holds
if and only if all three conditions below hold.

1. $a\in X$, $a\in Y$, $aRy$, and every $t\in X$ with $t\in Y$ and $tRy$
   equals $a$.
2. Some $b\in X$ satisfies $b\ne a$ and $bRy$.
3. Some $c\in Y$ satisfies $c\ne a$ and $cRy$.

There is no prior assumption that $a$ belongs to either domain, that the
domains are disjoint after deletion, or that $R$ is functional.

## Why the three sources are distinct

[Both surviving hits were present before deletion](src/gap_creation.miz#L85).
Since there was no gap then, some common input reached $y$.
[Any such input different from $a$ would survive](src/gap_creation.miz#L104),
so the [original common witness is $a$](src/gap_creation.miz#L137).
Conversely, $a$ rules out an old gap, uniqueness rules out a joint
survivor, and the two other hits give the [residual gap](src/gap_creation.miz#L178).

The [witness extraction](src/gap_creation.miz#L193) gives the following
memberships for the same output. Either surviving hit would contradict
uniqueness if it belonged to the opposite domain. In particular $b=c$
would put $b$ in $Y$. Thus $a,b,c$ are pairwise distinct.

| Source | In X | In Y | Reaches y |
| --- | --- | --- | --- |
| $a$ | yes | yes | yes |
| $b$ | yes | no | yes |
| $c$ | no | yes | yes |

These three rows suffice for an example. A fourth input in both domains
that misses $y$ leaves the conclusion unchanged. If it reaches $y$, the
same three rows still exist but uniqueness fails and no gap opens. If
instead the original three rows lose the edge from $a$, the gap already
exists and persists.

## Scope of the result

* [#154, ImageGapEdits](https://github.com/aabaa/mizar-evo-base/pull/154)
  assumes an old gap for deletion. It asks when a side loses its last hit.
  Here both hits survive and a common witness is lost. Reversing the
  two-sided addition law would require first establishing $a\in X$ and
  $a\in Y$. G-F derives both.
* GAP3 (`GapTriangle`, `3583a79`) starts with adjacent gaps on three
  supplied domains and uses a third pair gap to force three witnesses.
  G-F uses two domains and one edit. Its distinguished witness belongs
  to both original domains.
* G-A/B concerns supplied additions and irredundant repairs. G-C concerns
  repairs across outputs. G-D/E adds to one side. The stopped OBS1–3 and
  Q-A/B obligations concern observation changes and anchored cliques.
  None of these proofs was used or replayed.

## Local evidence

The first and only locked, offline JSON comparison exited 0 with
`success: true`, null error and empty stderr. All seven inputs and the
executable retained their hashes. The package contained the two Cargo
manifests, lockfile, `foundation/src/lib.rs`, the unchanged `relations`
and `subset` leaves and [the new root](src/gap_creation.miz). The root
adds only predicates and one theorem. Static review counted 36
justifications with at most six atoms each. Formal admission remains pending.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Source | `39a0b0ccb3392068e23f0b5a7475a67ea0908b96974091d8b6cee9184cb0a2ea` |
| Raw stdout | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

An independent finite check enumerated both domains and the inputs
reaching one output over universes of size zero through five. Deletion
ranged over every input and one absent point. All 219,345 cases agreed,
including 2,320 new gaps and 3,114 choices of witness triples.
