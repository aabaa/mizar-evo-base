# N9M02 · Joint replacement of two forced gap sources

[JointForcedGapReplacement](src/joint_forced_gap_replacement.miz#L141-L156)
keeps $R,X,Y$ fixed. An old gap is an output reached from $X$ and
from $Y$ but from no source in $X\cap Y$. Every gap lies in the range
of $R$. Write $H_P(y)$ for the sources in $P$ reaching $y$.

Let $A$ cover all old gaps, with distinct forced members $a,b$. Take
$C=A\setminus\{a,b\}$ and distinct $e,f$ outside $A$. The supplied
joint pool $B$ contains $e,f$ and satisfies $B\setminus\{e,f\}=C$,
so $B=C\cup\{e,f\}$. Put $U=\{y\mid y\text{ is an old gap and } H_C(y)=\varnothing\}$.

**The joint pool covers and both $C\cup\{e\}$ and $C\cup\{f\}$ fail
if and only if** all three conditions hold.

1. Each $y\in U$ is reached by $e$ or $f$, possibly both.
2. Some $y\in U$ is reached by $e$ alone among the two.
3. Some $z\in U$ is reached by $f$ alone among the two.

The private gaps must differ. Under these equivalent conditions every
covering subset of $B$ contains both $e$ and $f$, and neither can be
deleted while preserving coverage. Joint coverage by itself would allow
a redundant candidate.

## How the proof uses #258

The direct source is [#258 at 1371b188](https://github.com/aabaa/mizar-evo-base/blob/1371b18873971f477060a5e198779aaaece1acae/foundation/src/two_forced_gap_replacement.miz#L139-L149).
The saved publication, Git source and successful input agree byte for
byte. The seven-input comparison leaves room for one article. It retains
#258 lines 2–53, 61–80 and 100–114 and derives the needed results locally.

- [Point and the two original losses](src/joint_forced_gap_replacement.miz#L159-L530)
  use #258 lines 160–334. For a member of a covering pool, being forced
  is equivalent both to having a sole gap and to failure of its deletion.
  Each original forced member supplies a sole gap. A hit from $C$ would
  be a rival in $A$, so both gaps belong to $U$.
- [Obstruction](src/joint_forced_gap_replacement.miz#L532-L675)
  derives the forward implication of #258's failure test for a fresh
  $q$. Its enlarged pool is $A\cup\{q\}$, which still covers. Since
  $q\ne a,b$, deleting $d\in\{a,b\}$ leaves a hit precisely when
  some member of $A$ other than $d$ hits or $q$ hits. This is the
  [safe_after test](src/joint_forced_gap_replacement.miz#L90-L105).
  Deleting both leaves $C\cup\{q\}$, whose failure is fails_alone.
  If both individual deletions are safe, a failed singleton supplies a
  gap missed by $C$ and $q$. The deletion of $a$ forces a hit from $b$
  there, and deleting $b$ forces one from $a$. Any third source in $A$
  would lie in $C$. Lines 582–609 and 632–659 adapt #258 lines 499–526
  and 539–566. This gives exactly #258's missed_pair at the same output.
- [Partner](src/joint_forced_gap_replacement.miz#L678-L848) uses this
  implication at lines 810–819. If either individual deletion failed
  already, its witness is missed by $C$ and $q$. Otherwise the exact
  pair obstruction supplies such a witness. In each case coverage of
  $U$ forces the other candidate $p$ to hit it. Conversely a private
  gap for $p$ directly defeats $q$ alone. Neither safe deletion is a
  hypothesis of N9M02.
- [Hits through Equivalence](src/joint_forced_gap_replacement.miz#L851-L1053)
  split the members of $B$ into $C$ and the two fresh points. This
  identifies joint coverage with condition 1 and applies Partner in
  both orders. [Force and Indispensable](src/joint_forced_gap_replacement.miz#L1056-L1204)
  rule out every rival at a private gap and apply Point in the covering
  $B$ to each new member.

For example, three old gaps can have incoming sources among $A\cup\{e,f\}$
equal to $\{a,e\}$, $\{b,e\}$ and $\{a,b,f\}$, with $A=\{a,b\}$.
Take disjoint singleton domains outside this pool, each reaching all
three gaps. With $e$ alone, either original deletion is safe, but the
third gap defeats simultaneous deletion. With $f$ alone, even deleting
$a$ loses the first gap. The two candidates together cover all three.

## Saved comparison

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Fixed executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| #258 article | `552399ab35037a7870ec9bb338a659ef672cd2a3f4efabed5503c5248fa387dc` |
| N9M02 article | `8187ec51f5d734bfbee35233d51f357a76ad17a50eb2ef86e2627bcf527e94ac` |

The sole locked offline run exited 0 with JSON success, null error and
empty stderr. The executable and all seven inputs matched before and
after. Two static checks covered 199 justifications with a maximum of
six atoms. The verifier does not report runtime atom counts.

The finite supplement tested 131,072 inputs across two families.
It varied both domains on four sources with two outputs, then varied
the pool edges on three gaps with a fourth output blocked by a shared
domain source. Of 8,624 eligible cases, 1,504 satisfied both sides.
Among their 3,008 failing singleton choices, 324 had both individual
deletions safe. Forced membership was checked by intersecting all
covering subpools. Independent audit and formal admission remain pending.
