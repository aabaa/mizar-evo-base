# N12M08 · Restoring all gaps after joint removal

[GapRestorationAfterJointRemoval](src/gap_restoration_after_joint_removal.miz#L183-L198)
uses the fixed relation $R$ and domains $X,Y$ of
[#292](https://github.com/aabaa/mizar-evo-base/blob/67c1b5a1822aca162098ce286254ae344003a671/foundation/src/joint_old_candidate_removal.miz#L138-L149).
An old gap is an output reached from each domain but from no source in
$X\cap Y$. Write $H_P(y)=\{x\in P\mid xRy\}$. A pool covers if it hits
every old gap. A forced member belongs to every covering subpool and
cannot be deleted while preserving coverage.

Start with a cover $A$ and distinct forced members $a,b$. Let
$C=A\setminus\{a,b\}$ and $B=C\cup\{e,f\}$ for distinct $e,f$ outside
$A$. Assume $B$ covers and each of $C\cup\{e\}$ and $C\cup\{f\}$ fails.
Take distinct $c,d\in C$ such that deleting either one alone from $B$
preserves coverage. Set $D=B\setminus\{c,d\}$. For any $g\notin D$ set
$T=D\cup\{g\}$. The [pool equations](src/gap_restoration_after_joint_removal.miz#L153-L159)
allow a fresh source or reintroducing a deleted source.

## Which gaps must g reach?

Among old gaps, define $L$ by $H_B(y)=\{c,d\}$. Then

$$
L=\{y\mid y\text{ is an old gap and } H_D(y)=\varnothing\},
\qquad T\text{ covers}\iff \forall y\in L,\ gRy.
$$

**When $T$ covers, $g$ is forced exactly when $L$ is nonempty.**
Every member of $L$ then has $g$ as its only source in $T$. If $L$ is
empty, $D$ already covers. If even one member is missed, repair fails.

## Which witnesses survive?

Write $W_P(p)$ for the old gaps with $H_P(y)=\{p\}$ and $G$ for the
outputs reached by $g$. For each of $p=e$ and $p=f$, independently,
the [witness test](src/gap_restoration_after_joint_removal.miz#L161-L181)
gives the following criteria.

| Question | Answer |
| --- | --- |
| Which original witnesses in $B$ remain exclusive? | $W_B(p)\setminus G$ |
| Which gaps are exclusive in the final pool? | $W_D(p)\setminus G$ |
| Is $p$ forced when $T$ covers? | Exactly if $W_D(p)\setminus G\ne\varnothing$ |

Each $W_B(p)$ is nonempty. Deletion can enlarge it. For example take
$A=\{a,b,c,d\}$ and four old gaps with incoming sources in
$A\cup\{e,f,g\}$ as follows. Two disjoint singleton domains outside
these pools can each reach all four outputs.

| Gap | Incoming sources | Hits in $B$ | Hits in $D$ | Hits in $T$ |
| --- | --- | --- | --- | --- |
| 1 | $a,e,g$ | $e$ | $e$ | $e,g$ |
| 2 | $b,f$ | $f$ | $f$ | $f$ |
| 3 | $c,d,g$ | $c,d$ | none | $g$ |
| 4 | $c,e$ | $c,e$ | $e$ | $e$ |

Gap 3 forces $g$. The original witness for $f$ survives. The original
witness for $e$ is lost, yet gap 4 still forces $e$. Adding an edge
from $g$ to gap 4 makes $e$ removable while preserving the repair.

## Proof dependencies

The seven inputs allow one new article. It derives the following steps
locally. Both parent articles match their Git commits, published sources
and saved successful inputs byte for byte.

1. [Definitions and hypotheses](src/gap_restoration_after_joint_removal.miz#L3-L137)
   retain #292 lines 3–137, including
   [#278 lines 3–113](https://github.com/aabaa/mizar-evo-base/blob/ff295088a074c236e0a4d71b8f9e1d875ce69033/foundation/src/post_joint_replacement_redundancy.miz#L3-L113).
   Original coverage and forced membership of $a,b$ fix the setting.
   Once the joint outcome is assumed, the proof only needs the original
   pool equation and freshness to [keep both $e,f$ in $D$](src/gap_restoration_after_joint_removal.miz#L757-L814).
2. [Point through Indispensable](src/gap_restoration_after_joint_removal.miz#L209-L638)
   use #278 lines 163–592. Each failed singleton gives the opposite
   point a private gap by coverage of $B$. Point converts a sole gap
   into forced membership and the failure of deletion in a covering
   pool. The [two applications](src/gap_restoration_after_joint_removal.miz#L1685-L1705)
   use those forced members and their membership in $D$.
3. [Rescue](src/gap_restoration_after_joint_removal.miz#L640-L719)
   derives the forward direction of [#278 Old](https://github.com/aabaa/mizar-evo-base/blob/ff295088a074c236e0a4d71b8f9e1d875ce69033/foundation/src/post_joint_replacement_redundancy.miz#L596-L599)
   using its rival split at lines 635–674. [Rescued](src/gap_restoration_after_joint_removal.miz#L815-L830)
   applies it to each separate deletion. At a gap missed by $D$, neither
   $e$ nor $f$ hits. A hit by one deleted source must therefore have a
   rival in $C$, and [PartnerEdge](src/gap_restoration_after_joint_removal.miz#L893-L942)
   makes that rival the other deleted source.
4. [Lost and Loss](src/gap_restoration_after_joint_removal.miz#L961-L1138)
   retain the output $y$ of [#292 Lost](https://github.com/aabaa/mizar-evo-base/blob/67c1b5a1822aca162098ce286254ae344003a671/foundation/src/joint_old_candidate_removal.miz#L993-L1149)
   before existential introduction. Lines 1044–1093 use rescue in both
   orders. [Spares](src/gap_restoration_after_joint_removal.miz#L833-L890)
   gives the converse. Testing only $C$ would overlook hits by $e,f$.
5. [Omit, Hits and Restoration](src/gap_restoration_after_joint_removal.miz#L1158-L1350)
   split a hit in $T$ into a hit in $D$ or an edge from $g$, then use
   Loss in both directions. [Essential](src/gap_restoration_after_joint_removal.miz#L1353-L1430)
   identifies failure of deleting $g$ with #292's existential ExactDef.
   Point is used on $T$ only under coverage.
6. [Rivals and FinalGaps](src/gap_restoration_after_joint_removal.miz#L1457-L1548)
   adapt #278 lines 631–722 to one addition. [OriginalGaps](src/gap_restoration_after_joint_removal.miz#L1551-L1592)
   uses #292 lines 706–731 to lift any rival in $D$ to $B$ without
   requiring $D$ to cover. [FinalPoint](src/gap_restoration_after_joint_removal.miz#L1595-L1683)
   transfers the existential witness in both directions using all of
   $W_D(p)$, then applies Point to the successful repair.

## Local comparison

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| #292 article | `e2f9c9ce658253f5f36c91ab7db44024bcf24e0baff8ff4d603f268a8f0797ce` |
| #278 article | `b7f0201eae5e5adb4e4de6425cb4bc2fc294e27252268745af33e199a510e23e` |
| N12M08 article | `12f4fa330aa21ddd7377ad08782fd1ee60a38611a30d1ebe593c84f7db74533f` |

The sole locked offline comparison exited 0 with JSON success, null
error and empty stderr. All seven inputs and the executable retained
their hashes. Two static checks covered 294 justifications and 29
explicit witnesses with a maximum of six atoms. The processor supplies
no runtime atom counts.

A supplementary enumeration checked 229,842 eligible cases. In 222,674
successful additions, 8,816 required $g$. Of the 7,168 failed additions,
128 hit some but not all lost gaps. Forced membership was checked by
intersecting covering subpools. Independent audit remains pending.
