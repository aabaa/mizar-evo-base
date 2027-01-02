# Which observation forces each exclusion?

[DualObservationExclusionPartition](src/dual_observation_exclusion_partition.miz#L163-L206)
is an original Base result for [N12M13](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8303240479).
Let $F:A\to B$ and $G:A\to C$ be total maps. Supply the total pair map
$H(x)=(F(x),G(x))$ and $U\subseteq A$ represented by it, so
$U=H^{-1}[W]$ for some $W\subseteq B\times C$.

Keep $U\subseteq D\subseteq A$. Write $M_F$ for the greatest such $D$
with $U=D\cap F^{-1}[V]$ for some $V\subseteq B$, and similarly for $M_G$.
The greatest domain allowing **both separate tests** is $M=M_F\cap M_G$.
A point of $A$ is mandatory to exclude exactly when it lies outside $M$.
Indeed, every successful retaining domain lies in $M$, and $M$ itself works.

## Partition and witnesses

For $x\in A\setminus U$, write $C_F(x)$ when some $u\in U$ satisfies
$F(u)=F(x)$ and $G(u)\ne G(x)$. Swap the maps for $C_G(x)$. Both tests
are false on $U$. **F-only** means that F alone forces deletion.

| Class | Collision test | Position among the maxima |
| --- | --- | --- |
| $E_F$ (F-only) | $C_F(x)\land\neg C_G(x)$ | $M_G\setminus M_F$ |
| $E_G$ (G-only) | $C_G(x)\land\neg C_F(x)$ | $M_F\setminus M_G$ |
| $E_{FG}$ (both) | $C_F(x)\land C_G(x)$ | $A\setminus(M_F\cup M_G)$ |

These classes are pairwise disjoint and their union is $A\setminus M$.
For a shared exclusion, **every** F witness $u$ and G witness $v$ in $U$
satisfy $u\ne v$. The first agrees with $x$ under F and the second differs.
For exterior $x$, $C_F(x)$ is equivalent to $F(x)\in F[U]$. A matching
member of $U$ must differ under G since otherwise $H$ would give both
inputs the same membership. The same argument applies to $C_G$.

| Comparison | Necessary and sufficient condition |
| --- | --- |
| $M_F\subseteq M_G$ | $E_G=\varnothing$ |
| $M_G\subseteq M_F$ | $E_F=\varnothing$ |
| $M_F=M_G$ | $E_F=E_G=\varnothing$ |
| $M_F\subsetneq M_G$ | $E_G=\varnothing$ and some $x\in E_F$ |
| $M_G\subsetneq M_F$ | $E_F=\varnothing$ and some $x\in E_G$ |

In the first strict case the witness $x$ has $F(x)=F(u)$ for some $u\in U$
and $G(x)\notin G[U]$. In the reverse case it has $G(x)=G(v)$ for some
$v\in U$ and $F(x)\notin F[U]$. When both exclusive classes are inhabited,
the maxima are incomparable.

For example, take $U=\{a,b\}$ with outputs $(0,0),(1,1)$ and an exterior
point $z$ with output $(0,1)$. The diagonal pair target represents $U$.
Both maxima equal $U$, even though $z$ is excluded by both. Adding just
$x$ with output $(0,2)$ gives $M_F=U\subsetneq U\cup\{x\}=M_G$.
Adding just $y$ with output $(2,1)$ to the original three points gives
$M_G=U\subsetneq U\cup\{y\}=M_F$. Adding both gives incomparability.
For $U=\varnothing$ or $U=A$ all three classes are empty and both maxima
equal $A$.

## Dependence on the published proofs

Only the [relations](src/relations.miz) and [subset](src/subset.miz)
articles are imported in the seven-file comparison. The proof derives
the needed clauses locally from the published definitions. The
[hypotheses](src/dual_observation_exclusion_partition.miz#L164-L167)
match #284 lines 137–140 and #233 lines 106–109. Neither observation
needs to be injective, binary, or finite.

* [#284, definitions and maxima](https://github.com/aabaa/mizar-evo-base/blob/6e7cb18ad2b959c6f0e83f0c5ac81fdeacbf2b82/foundation/src/dual_single_observation_domain.miz#L7-L144)
  gives the bounded images, restriction by input domain, collision predicate
  and greatest-domain specifications used [here](src/dual_observation_exclusion_partition.miz#L7-L126).
  [Cover through One](src/dual_observation_exclusion_partition.miz#L211-L675)
  use [#284 lines 156–603](https://github.com/aabaa/mizar-evo-base/blob/6e7cb18ad2b959c6f0e83f0c5ac81fdeacbf2b82/foundation/src/dual_single_observation_domain.miz#L156-L603)
  to derive $M_F=U\cup\{x\in A:F(x)\notin F[U]\}$ and its universal
  property. One also proves saturation on the maximum for use in Blocked.
  [Restrict and Meet](src/dual_observation_exclusion_partition.miz#L677-L905)
  reuse [#284 lines 605–833](https://github.com/aabaa/mizar-evo-base/blob/6e7cb18ad2b959c6f0e83f0c5ac81fdeacbf2b82/foundation/src/dual_single_observation_domain.miz#L605-L833)
  to restrict the separate targets and intersect the upper bounds.
  [MaxF through Greatest](src/dual_observation_exclusion_partition.miz#L1317-L1356)
  apply these results to the actual maps.
* [#233, contrast and joint closure](https://github.com/aabaa/mizar-evo-base/blob/94479ee2532511d2d9a9c2f75c79c7b3e0a3f136/foundation/src/observation_removal_obstructions.miz#L83-L109)
  and its [pair-row argument](https://github.com/aabaa/mizar-evo-base/blob/94479ee2532511d2d9a9c2f75c79c7b3e0a3f136/foundation/src/observation_removal_obstructions.miz#L489-L581)
  yield [JointRows and both orientations](src/dual_observation_exclusion_partition.miz#L1187-L1315).
  [Leak](src/dual_observation_exclusion_partition.miz#L907-L989)
  follows [#284 lines 835–917](https://github.com/aabaa/mizar-evo-base/blob/6e7cb18ad2b959c6f0e83f0c5ac81fdeacbf2b82/foundation/src/dual_single_observation_domain.miz#L835-L917)
  to turn a missing point into an actual contrast with a member of $U$.
* For the converse, [#233 lines 435–485](https://github.com/aabaa/mizar-evo-base/blob/94479ee2532511d2d9a9c2f75c79c7b3e0a3f136/foundation/src/observation_removal_obstructions.miz#L435-L485)
  refute saturation using a shared edge. [Blocked and TestPoint](src/dual_observation_exclusion_partition.miz#L991-L1069)
  fix the exterior endpoint and apply the argument on the appropriate single
  maximum. [Obstructions through Differences](src/dual_observation_exclusion_partition.miz#L1358-L1493)
  use both implications to identify all three classes. Distinct specializes
  [#233 lines 629–714](https://github.com/aabaa/mizar-evo-base/blob/94479ee2532511d2d9a9c2f75c79c7b3e0a3f136/foundation/src/observation_removal_obstructions.miz#L629-L714)
  to the same exterior endpoint.
* [Compare and Mutual](src/dual_observation_exclusion_partition.miz#L1071-L1185)
  turn a difference into an existential witness to failed inclusion and
  prove equality by extensionality. [IncludeF through StrictG](src/dual_observation_exclusion_partition.miz#L1495-L1602)
  apply these laws to the two exclusive classes. The witness in
  [has_exclusion](src/dual_observation_exclusion_partition.miz#L128-L148)
  belongs to the larger maximum and carries the indicated collision.

## Saved comparison

The sole locked, offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` and processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned exit 0, JSON success
and empty stderr. All seven inputs kept their hashes. The article SHA-256
is `32d493fad4cb64a7656bd6a0341883915722694d4d953fddaf63ae8fe294cf14`.
Static review covered 265 justifications with a maximum of six atoms.
The verifier emitted no runtime atom trace.

Supplementary enumeration used input sizes 0–4 and codomain sizes 0–3.
It checked 11,148 pairs of maps, 111,312 eligible choices of maps and $U$,
and 576,028 retaining domains. The maxima were equal in 41,568 cases,
strictly included in 28,584 cases each way and incomparable in 12,576.
Independent saved-evidence audit and formal admission remain pending.
