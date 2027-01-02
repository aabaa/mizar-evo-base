# N5M14 · Forced repair points after candidate removal

[ForcedRepairRemoval](src/forced_repair_removal.miz#L92-L103) fixes the
relation $R$ and input domains $X,Y$. An old gap is an output reached
from both domains but from no member of their intersection. Write
$H_A(y)=\{x\in A : xRy\}$ for the candidates reaching $y$.
This is notation for a point test. The proof requires no new set to exist.
Every old gap is in the range of $R$ by its hit from $X$.

Suppose $A$ covers every old gap, $a\in A$, and a supplied $B$ satisfies
$x\in B\iff x\in A\land x\ne a$ for every $x$. Suppose $B$ also covers.
Write $F_P(b)$ for [forced membership](src/forced_repair_removal.miz#L45-L52)
in pool $P$.

* Every point forced in $A$ belongs to $B$ and is forced there.
* For $b\in B$, the exact change is

$$
F_B(b)\land\neg F_A(b)
\iff
\neg F_A(b)\land
\exists y\,\bigl(\mathrm{old\_gap}(R,X,Y,y)\land H_A(y)=\{a,b\}\bigr).
$$

A separate clause needs only a covering $A$ and distinct $a,b\in A$
whose individual removals each preserve coverage. Removing both loses
coverage iff the same two-point witness exists. No supplied deletion
set or safety hypothesis on any third candidate is needed.

## How the proof uses #164

The source for [ForcedRepair at d0e21fc](https://github.com/aabaa/mizar-evo-base/blob/d0e21fc0596f72f50c00818faee5a2053a564b97/foundation/src/forced_repair.miz#L65-L71)
matched the published #164 article and its saved successful input.
The seven-file comparison permits a single new article. It preserves
[#164 lines 2–52](src/forced_repair_removal.miz#L2-L52) verbatim and
derives the needed point result inside the proof. The least-repair
clause of #164 is unused.

| #164 lines | Local proof | Use |
| --- | --- | --- |
| 65–68, 75–120 | [Point and Split](src/forced_repair_removal.miz#L110-L165) | Assume a covering pool $P$ and $p\in P$. A hit from any supplied subpool either survives deletion of $p$ or comes from $p$ itself. |
| 122–173 | [Blocked and Need](src/forced_repair_removal.miz#L167-L220) | Test the deletion clause at $p$. If deletion fails, coverage by $P$ supplies the missing hit, making $p$ the sole source at that gap. |
| 175–237 | [Enough](src/forced_repair_removal.miz#L222-L284) | The sole hit forces membership in every supplied covering subpool and rules out deletion of $p$. This proves both halves of the original definition. |

[Retained and Kept](src/forced_repair_removal.miz#L442-L575) first use
$B$ itself as a supplied competitor in $A$. For each forced member the
point criterion gives a gap with a sole source in $A$. Any alternative
source in $B$ would also be in $A$. The same gap therefore certifies
forced membership in $B$.

[Joint](src/forced_repair_removal.miz#L286-L440) fixes one gap missed
after both deletions. The hit surviving removal of $a$ must come from
$b$, since any third source would survive both. Removing $b$ alone
similarly gives the edge from $a$ to that very gap. Conversely, removing
the two exact sources leaves the gap uncovered.

[SafeA](src/forced_repair_removal.miz#L577-L598) uses $a\notin B$ to
exclude forced membership in $A$. For $b\in B$,
[Hits and the two transfers](src/forced_repair_removal.miz#L600-L719)
identify the sources left in $B$ after removing $b$ with those left in
$A$ after removing both. [The final step](src/forced_repair_removal.miz#L721-L760)
applies the point criterion in $B$ to this loss. When $b$ was optional
in $A$, the criterion in $A$ gives the second successful singleton
deletion, so Joint applies. An already forced $b$ can also participate
in a two-point witness at another gap, which explains the exclusion
on both sides.

For example, let $X=\{a,c\}$, $Y=\{b,d\}$ and $A=\{a,b,c\}$ with
distinct inputs. Let exactly $a,b$ reach $s$ and exactly $c,d$ reach
$t$, with no other edges and $s\ne t$. Either $a$ or $b$ can be removed
alone. Losing both exposes $s$. After removing $a$, the point $b$ is
newly forced and $c$ remains forced by $t$. This case falls outside
the global single-deletion safety hypothesis of the stopped FT task.
No earlier stopped proof was replayed.

## Local comparison

The sole locked, offline verification exited 0 with JSON success, null
error and empty stderr. All seven input digests and the executable
digest matched before and after. The inputs were the two Cargo manifests,
Cargo.lock, Foundation lib.rs, relations.miz, subset.miz and this article.
Static review covered 120 justifications with at most six atoms and
14 explicit witnesses. The verifier emits no runtime atom counts.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| #164 source | `b96aeea77c1c5522ec05a4083507d84bcea01eeaa69dbab4fb026468c4aae4ae` |
| New article | `c3174426b7d61a9b1fe288f90b0969a3549e0f784c0cd9c5aeeabcf38127ae2b` |
| Raw stdout | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

A supplementary finite check intersected all covering subpools for
each pool. It enumerated 962 relations with up to three inputs and
three outputs, or four inputs and up to two outputs. It checked
3,720,176 surviving candidates and 3,649,040 ordered pairs with both
single deletions safe. Of 148,356 joint losses, 672 occurred with a
forced third candidate. There were 8,640 surviving cases with a pair
witness and an already forced point.

Independent saved-evidence review and formal admission remain pending.
