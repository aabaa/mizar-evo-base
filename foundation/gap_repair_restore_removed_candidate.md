# N13M06 · Restoring one removed candidate after a repair

[GapRepairRestoreRemovedCandidate](src/gap_repair_restore_removed_candidate.miz#L152-L173)
proves that **either old candidate can replace the repair point**.
The test for any other forced member uses its exclusive gaps immediately
before the old candidate returns.

## Setting

Keep $R,X,Y$ fixed. An old gap is an output reached from both domains
but from no source in $X\cap Y$. Write $H_P(y)=\{x\in P\mid xRy\}$.
A pool covers when $H_P(y)$ is nonempty for every old gap. A forced
member belongs to every covering subpool and cannot be deleted while
preserving coverage.

Start with a cover $A$ and distinct forced $a,b\in A$. Set
$C=A\setminus\{a,b\}$ and $B=C\cup\{e,f\}$ for distinct $e,f$ outside
$A$. Assume $B$ covers and neither $C\cup\{e\}$ nor $C\cup\{f\}$ covers.
For distinct $c,d\in C$, assume each single deletion from $B$ succeeds
and $D=B\setminus\{c,d\}$ fails.

Let $q$ be either $c$ or $d$. All pools are supplied, with membership
specified by [removal](src/gap_repair_restore_removed_candidate.miz#L61-L66)
and [addition](src/gap_repair_restore_removed_candidate.miz#L130-L135).

- Every gap lost in $D$ has $H_B(y)=\{c,d\}$. Thus $D\cup\{q\}$ covers
  independently of any repair point.
- Let $g\notin D$ differ from both removed points and reach every lost
  gap. Then $T=D\cup\{g\}$ covers and forces $g$. In $V=T\cup\{q\}$,
  deleting $g$ preserves coverage and $g$ is no longer forced.
- For $h\in T$ with $h\ne g$ forced in $T$, let
  $W_T(h)=\{y\mid y\text{ is an old gap and } H_T(y)=\{h\}\}$.
  This set is nonempty. For $q=c$ (and equally for $q=d$),

$$
V\setminus\{h\}\text{ covers}
\iff h\text{ is no longer forced in }V
\iff \forall y\in W_T(h),\ qRy.
$$

### Why the timing matters

Take $A=\{a,b,c,d,h\}$. Two disjoint singleton domains outside all
pools each reach five outputs. The table lists all other incoming
sources. The last two columns give the hits before and after repair.

| Gap | Pool sources | Hits in $D$ | Hits in $T$ |
| --- | --- | --- | --- |
| 1 | $a,e$ | $e$ | $e$ |
| 2 | $b,f$ | $f$ | $f$ |
| 3 | $c,d,g$ | none | $g$ |
| 4 | $c,h$ | $h$ | $h$ |
| 5 | $d,h,g$ | $h$ | $h,g$ |

Only gap 4 still forces $h$. Restoring $c$ makes $h$ removable.
Restoring $d$ leaves $h$ forced. Using $B$ would miss gap 4, and
using $D$ would incorrectly require $c$ to reach gap 5. If the edge
from $g$ to gap 5 is omitted, both gaps force $h$ and reaching only
one is insufficient.

## Proof dependencies

The seven inputs allow one new article. It derives the needed steps
locally from the two published articles. Both match their Git sources
and saved successful inputs byte for byte.

1. [Definitions and hypotheses](src/gap_repair_restore_removed_candidate.miz#L3-L188)
   retain the setting of [#292 lines 3–149](https://github.com/aabaa/mizar-evo-base/blob/67c1b5a1822aca162098ce286254ae344003a671/foundation/src/joint_old_candidate_removal.miz#L3-L149)
   and [#306 lines 138–198](https://github.com/aabaa/mizar-evo-base/blob/d9843408e8578667af56663df7c52ecde8a595f0/foundation/src/gap_restoration_after_joint_removal.miz#L138-L198).
   The earlier replacement hypotheses specify the setting. Once the
   joint outcome is given, only its coverage of $B$ is needed here.
2. [Point](src/gap_repair_restore_removed_candidate.miz#L190-L365)
   derives #292 lines 160–334 for a member of a covering pool. It
   equates being forced, having an exclusive gap and failed deletion.
   [Spares and PartnerEdge](src/gap_repair_restore_removed_candidate.miz#L376-L496)
   use #292 lines 864–992. Successful single deletions give rivals
   directly in $B$. At a gap missed by $D$ the rival must be the other
   deleted point. [Lost and Loss](src/gap_repair_restore_removed_candidate.miz#L498-L615)
   apply this in both orders and keep the same output as #306 lines
   1118–1138. [Obstructed](src/gap_repair_restore_removed_candidate.miz#L617-L658)
   uses #292 lines 1152–1166 and joint failure to obtain a witness.
3. [Repair](src/gap_repair_restore_removed_candidate.miz#L660-L913)
   uses #306 lines 1148–1291, 1322–1348 and 1397–1428. Omitting the
   added point recovers the hits of $D$. The witness therefore forces
   the new point, and each of its exclusive gaps is a pair loss.
   [Alone and Independent](src/gap_repair_restore_removed_candidate.miz#L915-L952)
   apply the same repair implication to either old point.
4. [Test](src/gap_repair_restore_removed_candidate.miz#L1041-L1245)
   applies #306 lines 1457–1548 with the addition now from $T$ to $V$.
   A rival of $h$ in $V$ is a rival in $T$ or the restored $q$.
   Thus exactly the missed witnesses survive. Point applies because
   [coverage passes to V](src/gap_repair_restore_removed_candidate.miz#L997-L1039).
   [Taken, Redundant and Others](src/gap_repair_restore_removed_candidate.miz#L1247-L1330)
   apply this test to $g$ using the loss implication, then to each
   other forced member using its prior witness in $T$.

## Saved comparison

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| #292 | `e2f9c9ce658253f5f36c91ab7db44024bcf24e0baff8ff4d603f268a8f0797ce` |
| #306 | `12f4fa330aa21ddd7377ad08782fd1ee60a38611a30d1ebe593c84f7db74533f` |
| N13M06 | `f223cd5734d25d992b4d1a29cd72a4ad72813b28a08ab94b897f9087f919cac9` |

The sole locked offline verification exited 0 with JSON success, null
error and empty stderr. The executable and all seven inputs retained
their hashes. Both static checks covered 220 justifications and 21
explicit witnesses with a maximum of six atoms. The processor reports
no runtime atom count. Earlier drafts with a label conflict and a
seven-atom specialization were corrected before freezing.

A supplementary enumeration checked 394,272 restorations across
197,136 successful repairs. Of 500,536 tests of other forced members,
29,824 reached some but not all current exclusive gaps. Forced
membership was checked by intersecting covering subpools.
Independent audit remains pending.
