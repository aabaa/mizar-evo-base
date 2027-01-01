# RT1 and RT2 · Rectangularity after a map

[Owner scope, Formal #39](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8282537179) · [Original Base source](src/rectangle_image_transfer.miz)

**Comparison draft.** The sole scoped comparison passed for both
theorems. Independent review and formal admission remain pending.

## Supplied data and row tests

Let $R\subseteq A\times B$, $S\subseteq B\times C$ and
$T\subseteq A\times C$. The graph $S$ is total and single-valued on $B$.
For all objects $x,c$ we require

$$
xTc\iff\exists b\in B\;(xRb\land bSc).
$$

The bound on $b$ follows from the type of $R$. No row, graph or choice
function is constructed. The letter $R_x$ below abbreviates the point
test $xRb$ for $b\in B$, and likewise for $T_x$ on $C$.

We use the first equivalence in
[#125 B76](https://github.com/aabaa/mizar-evo-base/blob/aec67f4ba4c2a55d5d6ad9a80505452935aeddea/foundation/src/rectangle_row_equivalence.miz#L56).
For every $x,z\in A$ the rows agree or have no common column.
This is exactly three-edge closure. A common column lets one fill the
fourth corner in both orientations. Conversely the two rows in a
three-edge premise share a column, so agreement gives the missing edge.
The proof uses this bounded criterion directly.

## [RT1 · Transfer](src/rectangle_image_transfer.miz#L58)

Assume also that $S$ is injective. For every pair of source points,
overlap is equivalent before and after composition. Moreover $R$ is
rectangular iff $T$ is rectangular.

* **Agreement.** Following [#126 B75](https://github.com/aabaa/mizar-evo-base/blob/fc5ac1e27f562e29779a85a6779581db8a6e5c94/foundation/src/row_equality_after_composition.miz),
  keep the middle witness when changing between equal source rows.
  For reflection, fix $b\in B$ and take one output $c$ by totality.
  Injectivity gives $aTc\iff aRb$ for that column, since every path
  to $c$ must use $b$. Agreement at $c$ gives agreement at $b$.
* **Overlap.** Send a shared $b$ to one output $c$ by totality.
  Conversely, open the path from $x$ to a shared $c$. The column
  equivalence just proved recovers the edge from $z$ to that same $b$.
* If two image rows touch, reflect their overlap, use rectangularity of
  $R$, and preserve agreement. Starting with two touching source rows,
  preserve overlap, use rectangularity of $T$, and reflect agreement.

No surjectivity or inhabited carrier is required. Empty rows may agree
without touching. B84's [partial-injection theorem](https://github.com/aabaa/mizar-evo-base/blob/233f4a642afc13db39947cc156185f3e8d5091d1/foundation/src/rectangle_partial_injection.miz)
already entails the rectangle conclusion at total injections. RT1 records
pairwise overlap even for nonrectangular inputs. The rectangle corollary
and B75's internal agreement steps receive no separate novelty credit.

## [RT2 · Loss](src/rectangle_image_transfer.miz#L382)

Assume $R$ rectangular. There is no injectivity assumption. The image
fails the row criterion iff there are $x,z\in A$ with unequal, disjoint
source rows and outputs $c,d\in C$ satisfying

$$
xTc\land zTc\land\neg(xTd\iff zTd).
$$

These are actual edge tests in the supplied exact composite. In particular
$x\ne z$ and $c\ne d$ follow. The negative equivalence permits either
orientation of the single edge at $d$.

For necessity, suppose there is no such witness. Fix two touching image
rows and test any $d$. Equal source rows give the same test result by
copying a path in either direction. Otherwise rectangularity forces
disjoint source rows, and differing results at $d$ would supply the
forbidden witness. Hence the image rows agree. This proves necessity
by contraposition. For sufficiency, $c$ rules out disjointness and $d$
rules out agreement. RT2 uses no result from RT1.

For example take two source rows $\{0,1\}$ and $\{2\}$, with
$S(0)=S(2)=p$ and $S(1)=q\ne p$. The outputs $p,q$ witness loss.
Changing $S(1)$ to $p$ makes the images equal, so collision alone
does not diagnose failure.

## Evidence

Base `966bd357269e7e20ad62211fa444f634ef034749`, processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. The comparison used only
the new source, the two Cargo manifests, lockfile, Foundation library
root, `.relations` and `.subset`. No prior proof was imported or replayed.
The source SHA-256 is
`85752e3c3a6b89333bce7018327f221ddbc24728261472a2ec5d6f19301b4df3`.

The local archive `rt1-rt2-rectangle-image-transfer.tar.gz` contains
the source checks, preflight and raw comparison 001. Locked offline
metadata and verification each exited 0 with empty stderr. Verification
returned `success=true`. All seven input hashes were unchanged. The
structural audit found 119 justifications with at most six syntactic
atoms and three and four witness introductions respectively. Processor
identity uses saved provenance and binary hashes. No independent build
attestation or runtime atom trace is claimed.

**Separate finite supplement.** For sizes $0\le |A|,|C|\le3$ and
$0\le |B|\le4$, enumeration covered 450,518 relation and map pairs.
4,296 met the RT1 assumptions and 63,718 met the RT2 assumptions.
All 16,128 RT2 losses matched the explicit witness test. The two
populations overlap. These counts are supplementary only.

No ordinary Kernel acceptance, pin, signature, trust change, Gate 8,
integration or merge. Prior STOPs, #474 HOLD and #525 deferral stand.
