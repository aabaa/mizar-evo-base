# G-A and G-B · Repairing image gaps in two domains

[GapRepair](src/gap_repair.miz#L80) fixes the original edges of a relation
$R$ and takes three supplied domains $X,Y,U$. Write $xRy$ for
`ordered_pair(x,y) in R`. At an output $y$, let $H_D$ mean some $x$ in
$D$ reaches $y$. Let $C$ mean **one** such $x$ belongs to both $X$ and $Y$.
An old gap is $G=H_X\land H_Y\land\neg C$. The domains may overlap.

## G-A · Which gaps survive?

Add all of $U$ to both domains. The [source tests](src/gap_repair.miz#L89)
use $x\in D\lor x\in U$ on each side. A hit on that side becomes
$H_D\lor H_U$. A [common hit](src/gap_repair.miz#L133) becomes
$C\lor H_U$. Indeed, a common source outside $U$ must have belonged
to both original domains. Conversely, either an old common source or
any source in $U$ works on both sides. Thus

$$
G_{\mathrm{after}}(y)
\iff (H_X\lor H_U)\land(H_Y\lor H_U)\land\neg(C\lor H_U)
\iff G(y)\land\neg H_U.
$$

[All gaps are repaired](src/gap_repair.miz#L177) iff for every old gap
$y$ there is an $x\in U$ with $xRy$. The witness can depend on $y$.
Empty $U$ leaves exactly the old gaps. If either original side is empty,
there are no old gaps and every $U$ succeeds.

## G-B · When is a successful repair irredundant?

Assume $U$ repairs all gaps. [Every proper subset fails](src/gap_repair.miz#L223)
iff for each $a\in U$ some old gap $y$ satisfies

$$
aRy \quad\text{and}\quad
\neg\exists x\ (x\in U\land x\ne a\land xRy).
$$

The [proper subset test](src/gap_repair.miz#L73) ranges over $V\subseteq U$
and $a\in U$. Retain exactly the points satisfying $x\in V\land x\ne a$.
Every such choice omits $a$. Every proper subset occurs by taking it as
$V$ and choosing any missing $a$. Failure means an old gap has no retained
witness, by G-A. The output guard `y in graph_range(R)` is automatic from
either old hit. No edited domain or image set is constructed.

* [Necessity](src/gap_repair.miz#L238). Set $V=U$. For a gap exposed by
  omitting $a$, G-A supplies an original repair witness in $U$. Any witness
  different from $a$ would still be retained. Hence $a$ reaches that gap
  and is its only contributor in $U$.
* [Sufficiency](src/gap_repair.miz#L321). Choose the gap for the omitted
  $a$. A retained witness in $V$ would also be a witness in $U$ different
  from $a$. Thus the same gap defeats every reduction omitting $a$.

For example, let $X=\{p\}$ and $Y=\{q\}$ with distinct $p,q$ each reaching
both $s,t$. Let $a$ reach only $s$ and $b$ only $t$, with all four inputs
distinct and no other edges. Then $U=\{a,b\}$ is irredundant even though
$\{p\}$ also repairs both gaps. With $U=\{a\}$ every proper subset fails
but $t$ is still uncovered. This explains the success premise. If there
are no old gaps, only empty $U$ is irredundant. The theorem makes no
minimum-size or general existence claim.

## Prior comparisons and scope

* [#154, ImageGapEdits](https://github.com/aabaa/mizar-evo-base/pull/154)
  is the adopted individual comparison. Its add-both clause already gives
  $G(y)\land\neg aRy$ for a single addition. The saved successful source
  matched commit `1e8bdeb` and the audit input. It is absent from the
  fixed Base. The new proof splits existential witnesses for arbitrary
  $U$ directly from original edges and uses the all-output criterion in
  the omission argument. No separate credit for the singleton law.
* OBS1–3, `ObservationIncrement`, stopped at `kernel.theorem.unproved`.
  Its statement compares nested gains, two orders of attribution, joint
  loss with exactly two named sources and a uniqueness bound. None is
  required here. An old gap can have arbitrarily many original sources.
* W11 was excluded before comparison. The stopped B89
  `RowInclusionReflection` already asks whether inclusion of arbitrary
  images reflects input inclusion iff each input has a singleton column.
  Here exclusivity is relative to $U$ at old gaps. Each such output has
  at least two original sources, as the example illustrates.
* The stopped N5 `DistinguishingObservation` also uses omission to express
  proper subsets. Its witness is a pair of distinct rows agreeing on
  retained observations. G-B instead recovers an edge to an old gap from
  successful coverage. No earlier proof was imported or replayed.

## Local verification

The sole locked, offline JSON comparison of the combined theorem exited
0 with success, null error and empty stderr. The closed package contained
both Cargo manifests, the lockfile, `foundation/src/lib.rs`, the unchanged
[relations](src/relations.miz) and [subset](src/subset.miz) leaves, and
the new root. The executable and all seven input hashes stayed unchanged.
Static review counted 54 justifications with at most six atoms each.
Formal admission remains pending.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Source | `fcf4e66f71267e47509d1fe8be98e2ecc716376da34cf581d05ee37531b798c2` |
| Raw stdout | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

An independent finite check edited both domains directly and enumerated
all proper subsets. For input and output sizes 0 through 3 it checked
689 relations and 305,084 choices of relation and domains. All agreed,
including 46,058 irredundant repairs, 264 with multiple indispensable inputs.
