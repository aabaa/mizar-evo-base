# A common target for two preimage constraints

[JointPreimageConstraints](src/joint_preimage_constraints.miz#L94-L102) is an
original Base theorem for [Formal #39, N4M09](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8291966916).

Let $F:A\to B$ be total. For each $i=1,2$, supply $U_i,H_i\subseteq A$
and a witness $V_i\subseteq B$ satisfying
$U_i\subseteq F^{-1}[V_i]\subseteq H_i$. Write
$I_i=F[U_i]$ and $P_i=\{y\in B\mid F^{-1}[\{y\}]\subseteq H_i\}$.
An unused output belongs to both allowed sets. Supply $L=I_1\cup I_2$
and $G=P_1\cap P_2$ by their [membership laws](src/joint_preimage_constraints.miz#L74-L84).

$$
\begin{aligned}
&\exists V\subseteq B\quad \forall i\in\{1,2\},\quad
   U_i\subseteq F^{-1}[V]\subseteq H_i\\
&\qquad\Longleftrightarrow\quad I_1\subseteq P_2\ \land\ I_2\subseteq P_1 .
\end{aligned}
$$

The [joint targets](src/joint_preimage_constraints.miz#L468-L523) are
exactly the sets $V\subseteq B$ with $L\subseteq V\subseteq G$.
The two supplied solutions imply $I_1\subseteq P_1$ and $I_2\subseteq P_2$.
Consequently only the two cross inclusions remain to decide $L\subseteq G$.
When they hold, $L$ is the least solution and $G$ the greatest.
[IncompatibleDef](src/joint_preimage_constraints.miz#L54-L58) expresses
failure by universal exclusion. [ExtremaDef](src/joint_preimage_constraints.miz#L66-L72)
includes both solutions, the bounds on every solution and an explicit existence claim.

If there is no common target, for some $(i,j)=(1,2)$ or $(2,1)$ there
are $u\in U_i$, $x\in A\setminus H_j$ with $F(u)=F(x)$. The lower
constraint forces that output into the target, so its preimage also
contains the forbidden $x$. For example, take $A=\{a,b\}$, $B=\{p\}$
and $F$ constant. Put $U_1=\{a\}$, $H_1=A$, $U_2=\varnothing$ and
$H_2=\{a\}$. The targets $B$ and $\varnothing$ work separately.
Here the only witness pair is $(a,b)$. Changing $H_2$ to $\{b\}$
makes $(a,a)$ the only pair.

## Dependence on Base #135

The reference is [PreimageAllSolutions at 8bd76d9](https://github.com/aabaa/mizar-evo-base/blob/8bd76d91e64e588c4805fd6b73d7a3e127dd59f2/foundation/src/preimage_all_solutions.miz#L50-L57).
The six fixed support files leave one article slot. This article imports
only relations and subset and proves the required clause locally.

| #135 lines | Local lines | Use |
| --- | --- | --- |
| 5–13, 22–34, 42–48 | [5–35](src/joint_preimage_constraints.miz#L5-L35) | Identical bounded total graph, image, inverse image and whole-fiber allowed set. |
| 50–57, 70–79, 157–162 | [37–46](src/joint_preimage_constraints.miz#L37-L46), [95–125](src/joint_preimage_constraints.miz#L95-L125) | The interval retains $U,H\subseteq A$ and $V\subseteq B$. Totality and single-valuedness come from the graph hypothesis. |
| 163–308 | [125–272](src/joint_preimage_constraints.miz#L125-L272) | Both directions reproduced locally. Single-valuedness forces outputs of lower points into the target. Totality gives each lower point a selected output in the converse. |
| 55–57 | [326–371](src/joint_preimage_constraints.miz#L326-L371), [468–523](src/joint_preimage_constraints.miz#L468-L523) | Apply the interval to $V_1,V_2$ separately and again to an arbitrary common candidate. |

[Lines 374–465](src/joint_preimage_constraints.miz#L374-L465) convert
the supplied membership tests into inclusion rules.
[Lines 526–637](src/joint_preimage_constraints.miz#L526-L637) prove
the cross criterion, bound every solution and take $L$ as a witness.
[Lines 275–315](src/joint_preimage_constraints.miz#L275-L315) construct
the two inputs and their shared output in the proof by contraposition.
[Lines 638–645](src/joint_preimage_constraints.miz#L638-L645) apply that
argument in both directions. No saturation or surjectivity is assumed.
