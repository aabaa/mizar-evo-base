# N8M05 · Replacing two forced gap sources with one

[TwoForcedGapReplacement](src/two_forced_gap_replacement.miz#L139-L157)
addresses [owner item 5](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8297347272).
Fix the relation $R$ and both input domains $X,Y$. An old gap is an
output reached from each domain but from no source in their intersection.
Write $H_P(y)$ for the members of pool $P$ reaching $y$. This notation
abbreviates a point test.

Let $A$ cover the old gaps, let distinct $a,b$ be forced members of $A$,
and let $e$ be fresh. Supply $C=A\cup\{e\}$ by requiring $e\in C$ and
$C\setminus\{e\}=A$. Suppose deleting either $a$ or $b$ alone from
$C$ preserves coverage. Then

$$
\text{deleting both from }C\text{ fails}
\iff
\exists y\; (\mathrm{old\_gap}(R,X,Y,y) \land H_A(y)=\{a,b\}
             \land (e,y)\notin R).
$$

The failure test requires no supplied remainder. On success, every
supplied $B=C\setminus\{a,b\}$ covers the gaps and has $e$ forced.
There are [two distinct old gaps](src/two_forced_gap_replacement.miz#L115-L137)
$y,z$ with

$$
H_A(y)=\{a\},\qquad H_A(z)=\{b\},\qquad
H_B(y)=H_B(z)=\{e\}.
$$

## Proof dependencies

The seven-file comparison permits one new article. It keeps
[#235 lines 2–90](https://github.com/aabaa/mizar-evo-base/blob/590f0a0246c37920261eac39f6ae8b3d3439a4dc/foundation/src/forced_repair_removal.miz#L2-L90)
and [#249's private-gap test](https://github.com/aabaa/mizar-evo-base/blob/fd99851c6fe41884ab95a25d79afbb70b517ac64/foundation/src/gap_repair_redundancy.miz#L89-L95).
The proof derives the needed implications locally from those definitions.
The prior Git blobs match both their publications and successful inputs.

1. [Point](src/two_forced_gap_replacement.miz#L160-L334) preserves
   #235 lines 110–284 and #249 lines 118–292. For a member of a covering
   pool, forced membership is equivalent to having a sole gap and to
   failure of point deletion. This uses both clauses of forced membership,
   including comparison with every supplied covering subpool.
2. [Cut through Enlarged](src/two_forced_gap_replacement.miz#L336-L454)
   establish that $a,b$ are distinct in $C$, that $e$ survives both
   cuts and that $C$ covers. Every old gap lies in the range of $R$
   because $A$ supplies a hit. These are the cover and membership
   conditions for [#235 Joint](https://github.com/aabaa/mizar-evo-base/blob/590f0a0246c37920261eac39f6ae8b3d3439a4dc/foundation/src/forced_repair_removal.miz#L305-L440).
3. [Joint in C](src/two_forced_gap_replacement.miz#L456-L605) uses
   the two singleton assumptions at lines 497 and 537. At a lost gap
   the first surviving source must be $b$ and the second must be $a$.
   Any third source would survive both. Conversely an exact pair in
   $C$ witnesses loss. [Spare and Failure](src/two_forced_gap_replacement.miz#L608-L750)
   prove that a third hit in $C$ is equivalent to a third hit in $A$
   or an edge from $e$. Lines 707, 737 and 749 transfer the witness in
   both directions at the same output.
4. [SplitNew and Necessary](src/two_forced_gap_replacement.miz#L752-L824)
   generalize [#249 lines 502–558](https://github.com/aabaa/mizar-evo-base/blob/fd99851c6fe41884ab95a25d79afbb70b517ac64/foundation/src/gap_repair_redundancy.miz#L502-L558)
   and lines 570–602 to either $p=a$ or $p=b$. A hit surviving deletion
   of $p$ at an original private gap must come from $e$.
   [Inherit](src/two_forced_gap_replacement.miz#L954-L1073) uses Point
   in $A$ at lines 966–974 for existence, Necessary at 983 for the
   new edge and Rival at 1012 for exclusivity. Lines 1037–1049 and
   1058–1070 apply this argument separately with both original forced
   memberships and the corresponding successful deletions.
5. [Remaining, Repaired and Rival](src/two_forced_gap_replacement.miz#L826-L952)
   use the exact cut defining $B$. Success gives a surviving source
   there for each gap. Any rival to $e$ there would be an old source
   distinct from both $a$ and $b$. [Indispensable and Witnesses](src/two_forced_gap_replacement.miz#L1075-L1156)
   apply Point to $e$ in the covering $B$ at lines 1082 and 1102.
   If the two gaps coincided, $b$ would be an alternative to $a$ in $A$.
   Line 1145 supplies both outputs together.

For a failure example, take $A=\{a,b\}$, $X=\{b,e\}$ and $Y=\{a,d\}$
with four distinct sources. Give three outputs exactly the incoming
sources $\{a,b\}$, $\{a,e\}$ and $\{b,e,d\}$ respectively. All three
are gaps. Either single deletion succeeds. Removing both exposes the
first output, even though $e$ reaches both original private gaps.

## Saved comparison

The sole locked offline verification exited 0 with JSON success, null
error and empty stderr. The executable and seven input hashes matched
before and after. The six support files were Cargo.toml, Cargo.lock,
foundation/Cargo.toml, lib.rs, relations.miz and subset.miz.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| #235 article | `c3174426b7d61a9b1fe288f90b0969a3549e0f784c0cd9c5aeeabcf38127ae2b` |
| #249 article | `8c051b673a0bb5aa84dacf42be6c43a0ef26c3b6ccb6e760de09cb55909b7ad0` |
| N8M05 article | `552399ab35037a7870ec9bb338a659ef672cd2a3f4efabed5503c5248fa387dc` |
| Raw stdout | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

Two supplementary static checks covered 192 justifications with at most
six atoms each. The verifier emits no runtime atom counts. A finite
supplement computed forced membership by intersecting covering subpools
for relations with up to four sources and three outputs. Across 5,058
relations and 1,157,328 choices of relation and domains, 118,608 ordered
cases qualified. There were 114,000 successes and 4,608 failures.
In 14,472 successes $e$ reached an exact original pair gap. In 288
successes a third original source covered a shared gap missed by $e$.

Independent saved-evidence audit and formal admission remain pending.
