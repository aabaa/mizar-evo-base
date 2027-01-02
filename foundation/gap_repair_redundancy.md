# N7M06 · When a new candidate releases a forced point

[GapRepairRedundancy](src/gap_repair_redundancy.miz#L99-L109) fixes
$R,X,Y$ throughout. An old gap is an output reached from both $X$ and
$Y$ but from no member of $X\cap Y$. Write $H_P(y)$ for the sources in
pool $P$ reaching $y$. This abbreviates a point test.

Suppose $A$ covers every old gap, $a\in A$ is forced and $e\notin A$.
Supply $C=A\cup\{e\}$ by requiring $e\in C$ and
[the cut of $e$ from $C$ to be $A$](src/gap_repair_redundancy.miz#L294-L315).
Then $C$ covers, and

$$
\begin{aligned}
a\text{ is redundant in }C
&\iff C\text{ still covers when }a\text{ is omitted}\\
&\iff \forall y\;((\mathrm{old\_gap}(R,X,Y,y)\land H_A(y)=\{a\})
                  \Rightarrow eRy).
\end{aligned}
$$

* Every point forced in $C$ was already in $A$ and forced there.
* If $a$ is redundant in $C$, any supplied $B=C\setminus\{a\}$
  covers and $e$ is newly forced in $B$ relative to $C$.

The first equivalence uses [both forced-membership tests](src/gap_repair_redundancy.miz#L26-L52).
They compare all supplied covering subpools and all successful point
deletions. The equivalence holds independently of a supply for $B$.
There is no construction of a pool of all candidates.

## Proof and prior conditions

The single new article imports only the original relations and subset
leaves. It preserves [#164 lines 2–52](https://github.com/aabaa/mizar-evo-base/blob/d0e21fc0596f72f50c00818faee5a2053a564b97/foundation/src/forced_repair.miz#L2-L52)
and [#235 lines 54–83 and 87–90](https://github.com/aabaa/mizar-evo-base/blob/590f0a0246c37920261eac39f6ae8b3d3439a4dc/foundation/src/forced_repair_removal.miz#L54-L90).
The needed implications are proved locally from these definitions.

| Prior result | Conditions and actual inference |
| --- | --- |
| [#164 point criterion, lines 65–68, 75–237](https://github.com/aabaa/mizar-evo-base/blob/d0e21fc0596f72f50c00818faee5a2053a564b97/foundation/src/forced_repair.miz#L65-L237) | [Point](src/gap_repair_redundancy.miz#L118-L292) keeps #235 lines 110–284 verbatim. For a covering $P$ and $p\in P$, forced membership is equivalent both to a sole gap and to failure of deletion. [OldHits and Enlarged](src/gap_repair_redundancy.miz#L318-L376) lift actual hits from $A$ to $C$ and establish the range guard. [Test and Deletion](src/gap_repair_redundancy.miz#L560-L569) use $a\in C$ and this cover. |
| [#235 retention, lines 97–100, 454–575](https://github.com/aabaa/mizar-evo-base/blob/590f0a0246c37920261eac39f6ae8b3d3439a4dc/foundation/src/forced_repair_removal.miz#L454-L575) | Delete $e\in C$. Both $C$ and the exact remainder $A$ cover. [Kept](src/gap_repair_redundancy.miz#L408-L492) first tests $A$ as a supplied competitor, then restricts a sole gap from $C$ to $A$ using [LiftOther](src/gap_repair_redundancy.miz#L378-L405). [Optional](src/gap_repair_redundancy.miz#L493-L500) applies Kept at $e$ and uses $e\notin A$. |
| #164 in the original pool | [Exact](src/gap_repair_redundancy.miz#L732-L813) uses coverage of $A$, membership and original forcedness of $a$ at line 742. Its sole gap exists. The criterion supplies the edge from $e$ there. Every third source in $C$ would be an alternative in $A$, so lines 778–812 certify exactly the pair $a,e$. |
| [#235 newly forced criterion, lines 97–103](https://github.com/aabaa/mizar-evo-base/blob/590f0a0246c37920261eac39f6ae8b3d3439a4dc/foundation/src/forced_repair_removal.miz#L97-L103) | Now delete $a\in C$. [Remaining and Repaired](src/gap_repair_redundancy.miz#L663-L729) establish $e\in B$ and coverage of the exact cut $B$ from redundancy. [Promote](src/gap_repair_redundancy.miz#L816-L884) derives the pair-to-new direction using the lift of #235 lines 619–644. Any alternative in $B$ would be a third source in $C$. Hence deletion in $B$ fails and Point applies. [Lines 885–891](src/gap_repair_redundancy.miz#L885-L891) instantiate this implication at $e$ with Remaining, Optional and Exact. |

For [necessity](src/gap_repair_redundancy.miz#L502-L602), take **any**
prior sole gap of $a$. A hit surviving deletion in $C$ comes from an
old alternative or from $e$. Exclusivity rules out the old alternative.
Conversely, [Obstruction](src/gap_repair_redundancy.miz#L605-L661)
shows that if $a$ is still forced in $C$, its sole gap there was
already private in $A$ and $e$ missed it. The one pair witness in
Exact is sufficient only after the universal test has succeeded.

For example, let $X=\{a\}$, $Y=\{b,e\}$, and $A=\{a,b\}$ with
distinct sources. Let $a$ reach both $s,t$, $e$ only $s$, and $b$
only $t$, with $s\ne t$ and no other edges. Both outputs are gaps.
Only $s$ is private to $a$ in $A$. Adding $e$ releases $a$ and forces
nobody. Removing $a$ then forces **both** $e$ and $b$. The assertion
about other candidates concerns addition alone.

The private-gap test overlaps the exchange condition in stopped GX01.
N7M06 tracks forced membership across three pools, including the two
applications of removal from $C$. No earlier proof was rerun. GX01
and prior STOP and HOLD decisions remain unchanged.

## Saved comparison

The sole locked offline verification exited 0 with JSON success, null
error and empty stderr. The executable and all seven input hashes matched
before and after. The inputs were the two Cargo manifests, Cargo.lock,
Foundation lib.rs, relations.miz, subset.miz and this article.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| #164 article | `b96aeea77c1c5522ec05a4083507d84bcea01eeaa69dbab4fb026468c4aae4ae` |
| #235 article | `c3174426b7d61a9b1fe288f90b0969a3549e0f784c0cd9c5aeeabcf38127ae2b` |
| N7M06 article | `8c051b673a0bb5aa84dacf42be6c43a0ef26c3b6ccb6e760de09cb55909b7ad0` |
| Raw stdout | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

The following checks are supplementary. Two static checks covered 147
justifications with a maximum of six atoms and 15 explicit witnesses.
The verifier emits no runtime atom counts. A finite check intersected all
covering subpools across 962 relations. Of 219,492 eligible cases, 148,356
released $a$ and 71,136 kept it forced. In 8,640 cases $e$ hit some but
not all private gaps. In 3,408 successful cases another old candidate
became newly forced upon removal of $a$.

Independent saved-evidence audit and formal admission remain pending.
