# N10M05 · Which old candidates can be removed after joint replacement?

[PostJointReplacementRedundancy](src/post_joint_replacement_redundancy.miz#L141-L160)
keeps the relation $R$ and domains $X,Y$ fixed. An old gap is an output
reached from each domain but from no source in their intersection.
Write $H_P(y)=\{x\in P\mid xRy\}$ for the hits in a supplied pool $P$.
These sets abbreviate point tests.

As in [#266](https://github.com/aabaa/mizar-evo-base/blob/0e2a700944364c65212629d440a8185232f79b87/foundation/src/joint_forced_gap_replacement.miz#L141-L156),
$A$ covers the gaps, $a,b$ are distinct forced members, and
$C=A\setminus\{a,b\}$. The new pool $B=C\cup\{e,f\}$ has two
distinct new members outside $A$. Assume #266's **requires_both**.
The joint pool covers, and each of $C\cup\{e\}$ and $C\cup\{f\}$
fails. The proof derives forced membership of both new points.
The old forced pair specifies the replacement setting. Once the
joint outcome is known, the argument needs no further use of their
forced status or of coverage by $A$.

For $c\in C$, let $E_c$ consist of the old gaps with $H_C(y)=\{c\}$.
Then

$$
B\setminus\{c\}\text{ covers}
\quad\Longleftrightarrow\quad
\forall y\in E_c,\quad eRy\lor fRy.
$$

The choice of new source can vary with $y$. An empty $E_c$ makes $c$
removable. **The entire pool $B$ is inclusion-minimal iff every member
of $C$ is forced in $B$**, equivalently iff every $c\in C$ has a gap
in $E_c$ missed by both new points. This includes $C=\varnothing$.

## Witnesses and proof dependencies

| Member | Hits in $C$ at its witness | New sources hitting that gap |
| --- | --- | --- |
| $e$ | None | Only $e$ |
| $f$ | None | Only $f$ |
| $c\in C$ | Only $c$ | Neither |

The seven-file comparison permits one new article. It uses the
[original gap, cover and forced predicates](src/post_joint_replacement_redundancy.miz#L3-L53)
and derives the needed prior results locally. The prior Git sources match
their published Foundation files and saved successful inputs byte for byte.

1. [Point](src/post_joint_replacement_redundancy.miz#L163-L337) is
   [#235 lines 110–284](https://github.com/aabaa/mizar-evo-base/blob/590f0a0246c37920261eac39f6ae8b3d3439a4dc/foundation/src/forced_repair_removal.miz#L110-L284).
   For a member of a covering pool, being forced is equivalent both to a
   sole gap and to failure of its deletion. The pool used here is $B$.
   Applying this result to $C$ would require coverage that fails here.
2. [Partner, Force and Indispensable](src/post_joint_replacement_redundancy.miz#L362-L592)
   specialize #266's source split at lines 855–894. A failed singleton
   leaves a gap missed by $C$ and that singleton. Joint coverage gives
   the other new edge. Force from #266 lines 1056–1141 excludes every
   rival and applies Point. Using it in both orders supplies the first
   two rows of the table.
3. [Rivals](src/post_joint_replacement_redundancy.miz#L631-L722)
   adapts the deletion comparison of #235 lines 615–671. At the same
   output, a hit in $B$ other than $c$ is precisely a hit in $C$
   other than $c$, an edge from $e$, or an edge from $f$.
   [Restrict and Lift](src/post_joint_replacement_redundancy.miz#L725-L801)
   transfer the sole witness in both directions. The
   [universal test](src/post_joint_replacement_redundancy.miz#L803-L884)
   uses the edge from $c$ to place each exclusive gap in the graph range.
   Point then identifies removal with the absence of a surviving witness.
4. [Necessary and Sufficient](src/post_joint_replacement_redundancy.miz#L887-L1003)
   test minimality by both point deletions and arbitrary supplied
   covering subpools. A successful single deletion is itself a proper
   cover, and any proper covering subset omits a member whose deletion
   would succeed. Every combines the two new forced points with the old
   ones. Supplied uses the retention argument of #235 lines 474–488
   to prove $B\subseteq V$ for every covering $V\subseteq B$.
   [Witnesses](src/post_joint_replacement_redundancy.miz#L1005-L1065)
   gives the equivalent test using only the last row of the table.

For example, take $A=\{a,b,c,d\}$. Let five gaps have source sets
within $A\cup\{e,f\}$ equal to $\{a,e\}$, $\{b,f\}$, $\{a,c,e\}$,
$\{c,f\}$ and $\{d\}$. Two disjoint singleton domains outside the
pools can each reach all five. The first two gaps force $e,f$ in $B$.
The next two are exclusive to $c$ in $C$, even though $a$ also reached
the third gap in $A$. The new points split those two gaps, so $c$ can
go. The last gap keeps $d$ indispensable.

## Local evidence

The sole locked offline comparison exited 0 with JSON success, null
error and empty stderr. All seven files and the executable retained
their hashes. Two static reviews checked 175 justifications with a
maximum of six atoms and 15 explicit witnesses. The verifier reports
no runtime atom counts.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| #266 article | `8187ec51f5d734bfbee35233d51f357a76ad17a50eb2ef86e2627bcf527e94ac` |
| #235 article | `c3174426b7d61a9b1fe288f90b0969a3549e0f784c0cd9c5aeeabcf38127ae2b` |
| N10M05 article | `b7f0201eae5e5adb4e4de6425cb4bc2fc294e27252268745af33e199a510e23e` |

The finite supplement tested 286,720 inputs. Of 16,917 satisfying the
hypotheses, 4,880 had minimal replacements. Among 20,934 old candidate
tests, 18,198 allowed deletion and 2,736 required the candidate.
The first draft of the finite script skipped subpools. The corrected
enumerator was checked against all subsets on up to six sources before
the sole processor run. Both script records are preserved.

Independent saved-evidence audit remains pending. No formal admission,
pin or integration was performed.
