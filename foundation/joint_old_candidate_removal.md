# N11M08 · Removing two old candidates after joint replacement

[JointOldCandidateRemoval](src/joint_old_candidate_removal.miz#L138-L149)
keeps $R,X,Y$ fixed. An old gap is an output reached from each of $X,Y$
but from no source in $X\cap Y$. Write $H_P(y)=\{x\in P\mid xRy\}$.
A pool covers if it hits every old gap.

Start with a cover $A$ and distinct forced members $a,b$. Set
$C=A\setminus\{a,b\}$ and $B=C\cup\{e,f\}$ for distinct $e,f$ outside
$A$. Assume [#266's joint outcome](https://github.com/aabaa/mizar-evo-base/blob/0e2a700944364c65212629d440a8185232f79b87/foundation/src/joint_forced_gap_replacement.miz#L141-L150).
The pool $B$ covers, while $C\cup\{e\}$ and $C\cup\{f\}$ each fail.

Take distinct $c,d\in C$. Assume $B\setminus\{c\}$ and $B\setminus\{d\}$
each cover. For the supplied pool $D=B\setminus\{c,d\}$ the result is

$$
D\text{ fails to cover}
\quad\Longleftrightarrow\quad
\exists\text{ old gap }y\quad H_B(y)=\{c,d\}.
$$

**If $D$ covers, both $e$ and $f$ remain forced in $D$.** Every covering
subpool must contain them and deleting either one breaks coverage.

For example, let $A=\{a,b,c,d\}$ and take three gaps with incoming sources
in $A\cup\{e,f\}$ equal to $\{a,e\}$, $\{b,f\}$ and $\{a,c,d\}$.
Two disjoint singleton domains outside the pools can each reach all three.
The third gap survives either old deletion alone and disappears on joint
deletion. Adding the edge from $e$ to that gap makes joint deletion succeed.
In both examples $c,d$ are the only hits there in $C$. The test uses $B$.

## How the earlier proofs enter

The comparison admits a single new article alongside the six support
files. The proof derives the needed implications locally. Both Git
articles match their published sources and saved successful inputs.

1. [Definitions](src/joint_old_candidate_removal.miz#L3-L136) retain
   [#278 lines 3–113](https://github.com/aabaa/mizar-evo-base/blob/ff295088a074c236e0a4d71b8f9e1d875ce69033/foundation/src/post_joint_replacement_redundancy.miz#L3-L113)
   and #266's spare and joint hits (55–60, 68–73). The original cover
   and forced status of $a,b$ specify the replacement setting. Once the
   joint outcome is given, their earlier necessity is no longer needed.
   [OldMembers through Remain](src/joint_old_candidate_removal.miz#L789-L846)
   use the original deletion equation and freshness to keep $e,f$ in $D$.
2. [Point, Partner and Force](src/joint_old_candidate_removal.miz#L160-L589)
   use #278 lines 163–592, including #266 lines 159–333 and 1056–1141.
   A gap missed by $C$ and one new source must be hit by the other
   because $B$ covers. This gives each new point a sole gap in $B$.
   Point applies to covering pools and identifies forced membership
   with a sole gap. There is no assumption that $C$ covers.
3. [Rescue](src/joint_old_candidate_removal.miz#L591-L670) derives the
   forward direction of [#278's single deletion test](https://github.com/aabaa/mizar-evo-base/blob/ff295088a074c236e0a4d71b8f9e1d875ce69033/foundation/src/post_joint_replacement_redundancy.miz#L141-L152)
   using its rival split (635–674). If $p$ alone hits a gap in $C$,
   successful deletion of $p$ from $B$ forces $e$ or $f$ to hit it.
   [Rescued](src/joint_old_candidate_removal.miz#L847-L863) applies this
   to $c$ and $d$ separately.
4. [Lost](src/joint_old_candidate_removal.miz#L993-L1150) uses #266's
   source split (855–894) with $D,c,d$. At a gap missed by $D$, at least
   one of $c,d$ hits and neither fresh point hits. By Rescue that old
   source has a rival in $C$. [PartnerEdge](src/joint_old_candidate_removal.miz#L925-L974)
   forces the rival to be the other deleted point, since any third one
   would still be in $D$. Lines 1076–1125 apply this argument in both
   orders at the same output. [Spares](src/joint_old_candidate_removal.miz#L865-L922)
   identifies a third hit in $B$ with a hit in $D$, giving the exclusion
   and the [converse](src/joint_old_candidate_removal.miz#L1152-L1201).
5. [Retain](src/joint_old_candidate_removal.miz#L672-L755) transfers a
   sole gap from $B$ to any covering subpool containing its source.
   A rival in the subpool would already be a rival in $B$.
   [Preservation](src/joint_old_candidate_removal.miz#L1203-L1243)
   applies this to both forced points obtained from #266.

## Local comparison

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| #278 article | `b7f0201eae5e5adb4e4de6425cb4bc2fc294e27252268745af33e199a510e23e` |
| #266 article | `8187ec51f5d734bfbee35233d51f357a76ad17a50eb2ef86e2627bcf527e94ac` |
| N11M08 article | `e2f9c9ce658253f5f36c91ab7db44024bcf24e0baff8ff4d603f268a8f0797ce` |

The sole locked offline comparison exited 0 with JSON success, null
error and empty stderr. The executable and all seven inputs retained
their hashes. Both static checks covered 215 justifications with a
maximum of six atoms and 19 explicit witnesses. The processor reports
no runtime atom counts. A draft exceeding the static bound was revised
before freezing.

A finite supplement checked 278,528 inputs. Of 13,393 eligible cases,
936 lost at least one gap and 12,457 preserved coverage. The lost outputs
matched the exact pairs in every case. Forced membership was checked by
intersecting covering subpools. Independent audit remains pending.
