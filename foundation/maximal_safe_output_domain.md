# N6M01 · Maximal safe output domains

[MaximalSafeOutputDomain](src/maximal_safe_output_domain.miz#L141-L154) ·
[Owner request, item 1](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8294618564) ·
[Base #228 at 261e54e](https://github.com/aabaa/mizar-evo-base/blob/261e54eaf1e88e7da897b34f27bbd3b59a76b210/foundation/src/two_output_failure.miz#L144-L151)

**A safe domain is inclusion-maximal exactly when every outside output conflicts
with at least one retained output.** To keep a specified outside output, delete
all its partners. This deletion succeeds and is contained in every successful
deletion.

## Fixed image and partners

Keep $R\subseteq A\times B$, $S\subseteq B\times C$ and $T\subseteq A\times C$,
with $S$ total and single-valued on $B$. For all objects $x,c$,

$$xTc \iff \exists b\in B\;(xRb\land bSc).$$

Any two $R$ rows indexed by $A$ agree on $B$ or are disjoint there.
Write $L(W)$ for the same row law on the $T$ rows tested on $W$.
The full image stays fixed throughout. Assume $D\subseteq C$ and $L(D)$.
For $p\in C\setminus D$, write

$$K_p=\{q\in D:p\ne q\ \land\ \neg L(\{p,q\})\}.$$

Then $D$ is inclusion-maximal among safe subsets of $C$ iff every such
$K_p$ is nonempty. For every supplied $H\subseteq D$,

$$L((D\setminus H)\cup\{p\}) \iff K_p\subseteq H.$$

The theorem tests membership pointwise and proves agreement with $L(U)$ for
every supplied $U$ with exactly the edited members. For any supplied set
representing $K_p$, it proves $K_p\subseteq D$, success and leastness under
inclusion. No set existence or choice of a maximal domain is assumed.

## Why the local deletion suffices

On the same two rows, a common column and a distinguishing column witness
failure. Either column may be $p$. Two surviving old columns already pass
by $L(D)$, and the repeated column $p,p$ always passes. Thus the only
possible new failure uses $p$ and a surviving member of $K_p$.
Keeping $p$ forces deletion of that partner. This proves both directions,
including $K_p=\varnothing$ and $H=D$.

For example, take image rows $\{a,b,c\}$ and $\{a\}$ on $C=\{a,b,c\}$.
Disjoint source rows can realize these by mapping three points to $a,b,c$
and a fourth to $a$. With $D=\{b\}$, keeping $p=a$ requires deleting just
$b$. The deleted set misses the failing pair $\{a,c\}$ of #228's whole-domain
cover test. Here $c$ was already outside the domain. With the same rows and
$D=\{b,c\}$, both partners must go.

[Maximality](src/maximal_safe_output_domain.miz#L126-L139) tests each
$D\subseteq E\subseteq C$ and $p\in C$ by marking $p$ in $E\cup\{p\}$.
The edit removes $\{p\}$ then restores $p$, so this tests precisely that
extension. If it is safe, maximality requires $p\in D$. Taking $E=D$
detects every unblocked outsider. Taking $p\in E$ tests every member
of an arbitrary safe superset. Conversely, any safe marked extension is
itself a safe superset, so the usual inclusion condition forces its marked
point into $D$. The case $D=C$ is vacuous on outsiders.

## Proof dependencies

The seven-input comparison allows only the two shared imports. The proof
derives the required parts of [#228](https://github.com/aabaa/mizar-evo-base/blob/261e54eaf1e88e7da897b34f27bbd3b59a76b210/foundation/src/two_output_failure.miz)
locally. Line numbers on the left refer to that exact source.

| #228 lines | Local inference |
|---|---|
| 3–58, 116–129, 145 | [Lines 3–72](src/maximal_safe_output_domain.miz#L3-L72) preserve the row law, map, exact image, separated rows, bad pair and mate predicates. Lines 142–143 add the supplied safe cut. |
| 152–210, 267–296, 308–335 | [Exact, CopyPath, Match, Meet and Local](src/maximal_safe_output_domain.miz#L155-L243) retain the same middle witness. [Read and Complete](src/maximal_safe_output_domain.miz#L244-L349) use Local and Meet at 260 and 266. The source law at 293–297 and Match at 339–340 justify testing only separated source rows. |
| 468–506, 576–640, 671–762 | [Self and Pair](src/maximal_safe_output_domain.miz#L351-L435) recover both orientations on the actual unordered pair. Read at 384 and 387 tests the two orders. Complete at 431 recovers the law from those tests and the diagonal cases. |
| 764–852 | [Bridge and Exclude](src/maximal_safe_output_domain.miz#L437-L509) transfer the pointwise test to the original law at 471 and 483 and restrict it to two retained endpoints at 503–508. |
| 642–645, 828–898 | [Repair](src/maximal_safe_output_domain.miz#L511-L592) uses Exclude at 532 and Pair at 554. The old pair case uses the supplied safety at 512–516 and 568–569. Line 587 combines it with both positions of the inserted point. |
| New conclusions | [Required, Sufficient and Inclusion](src/maximal_safe_output_domain.miz#L594-L725) use Repair at 613, Exclude at 673 and Bridge at 716. [Deletions](src/maximal_safe_output_domain.miz#L727-L816) applies Repair at 746, 788 and 796 and Bridge at 752. Lines 801–812 prove the lower bound for every successful deletion. |

## Comparison record

The first and only locked offline comparison passed. Metadata and
verification exited 0 with empty stderr and verification reported
`success=true`. All seven inputs matched across four snapshots. The
static audit counted 174 justifications, at most six atoms each, and
three explicit witnesses. Separate finite checks covered 62,208 exact
two-row restrictions and 4,752 deletion choices.

- Base `966bd357269e7e20ad62211fa444f634ef034749`
- Processor `b909a5faba5cb31877c17e0d6f6359db3972eb55` by saved provenance and binary hash
- Source SHA-256 `7db52620fbe5b549be048c30a15e3d753b0c6c4898e05313e3c9ce0174df5364`

The local archive `n6m01-maximal-safe-output-domain.tar.gz` preserves the
parent checks, source, patch and raw comparison for independent review.
Review is pending. No commit, formal admission, pin change or merge.
