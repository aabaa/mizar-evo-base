# Where can either observation decide membership on its own?

[DualSingleObservationDomain](src/dual_single_observation_domain.miz#L136-L151)
is an original Base result for N10M13. Let $F:A\to B$ and $G:A\to C$ be
total maps, with supplied pair map $H(x)=(F(x),G(x))$. Fix $U\subseteq A$
represented by $H$, so $U=H^{-1}[W]$ for some $W\subseteq B\times C$.

Require $U\subseteq D\subseteq A$. On the same $D$ we want separate targets
$V\subseteq B$ and $Z\subseteq C$ satisfying

$$U=D\cap F^{-1}[V]=D\cap G^{-1}[Z].$$

The **greatest** such domain is

$$
M=M_F\cap M_G
 = U\cup\{x\in A:F(x)\notin F[U]\ \land\ G(x)\notin G[U]\},
$$

where $M_F=U\cup\{x\in A:F(x)\notin F[U]\}$ and similarly for $M_G$.
The choices $V=F[U]$ and $Z=G[U]$ work on every $D$ between $U$ and $M$.

## Why a pair target can work on a larger domain

A pair target must separate each exterior point from every member of $U$
in at least one coordinate. Separate tests require separation in **both**
coordinates. Take the following maps with $U=\{a,b\}$.

| Point | $F$ | $G$ | Membership in $M$ |
| --- | --- | --- | --- |
| $a$ | 0 | 0 | Retained in $U$ |
| $b$ | 1 | 1 | Retained in $U$ |
| $x$ | 0 | 1 | Shares $F$ with $a$ and $G$ with $b$ |
| $y$ | 0 | 2 | Shares $F$ with $a$ |
| $z$ | 2 | 1 | Shares $G$ with $b$ |
| $w$ | 2 | 2 | Retained outside $U$ |

The pair target $\{(0,0),(1,1)\}$ works on all six points.
$M_F=\{a,b,z,w\}$ and $M_G=\{a,b,y,w\}$ give $M=\{a,b,w\}$.
The two witnesses for $x$ are different. A single member matching both
coordinates would contradict pair representability.

## Proof and use of the prior articles

The seven-input comparison leaves one article for this proof. The needed
parts of the two published results are derived locally from their original
definitions. The [hypotheses](src/dual_single_observation_domain.miz#L137-L140)
are identical to #233 lines 106–109 and #237 lines 112–115. No injectivity,
finiteness or nonemptiness assumption is added.

* [Base #237, lines 7–109](https://github.com/aabaa/mizar-evo-base/blob/3fe3c056e21fd2365a28812fe1a06cfba68c16d0/foundation/src/observation_removal_restricted_domain.miz#L7-L109)
  supplies the graph, bounded images, target and single maximum definitions
  [used here](src/dual_single_observation_domain.miz#L7-L110). The graph
  stays fixed when the input bound changes. [Cover and Criterion](src/dual_single_observation_domain.miz#L156-L383)
  identify representation with saturation under shared outputs and give
  the actual image as a target.
* [One](src/dual_single_observation_domain.miz#L385-L603) derives the
  [#237 maximum argument](https://github.com/aabaa/mizar-evo-base/blob/3fe3c056e21fd2365a28812fe1a06cfba68c16d0/foundation/src/observation_removal_restricted_domain.miz#L708-L875)
  for an arbitrary observation. On a successful retaining domain, any point
  over the image of $U$ must belong to $U$. Conversely the proposed maximum
  retains $U$ and its preimage of that image equals $U$.
  [MaxF and MaxG](src/dual_single_observation_domain.miz#L1049-L1071)
  instantiate this result twice.
* [Restrict and Meet](src/dual_single_observation_domain.miz#L605-L833)
  reuse each target on the intersection, since shrinking the domain removes
  only exterior points. Every simultaneous solution lies in each single
  maximum by its universal property. [Greatest and Formula](src/dual_single_observation_domain.miz#L1073-L1097)
  apply this argument and distribute the common $U$ clause.
* [Base #233, lines 83–103](https://github.com/aabaa/mizar-evo-base/blob/94479ee2532511d2d9a9c2f75c79c7b3e0a3f136/foundation/src/observation_removal_obstructions.miz#L83-L103)
  supplies contrast and joint closure. [JointRows](src/dual_single_observation_domain.miz#L919-L1047)
  uses the supplied pair target via Criterion. Sharing both values gives
  a shared row of $H$, so membership propagates. This is precisely where
  pair representability strengthens a collision into a contrast.
* [Leak](src/dual_single_observation_domain.miz#L835-L917) specializes the
  [#233 obstruction](https://github.com/aabaa/mizar-evo-base/blob/94479ee2532511d2d9a9c2f75c79c7b3e0a3f136/foundation/src/observation_removal_obstructions.miz#L385-L428)
  with $x$ fixed. If $x\in A\setminus M_F$, its output belongs to $F[U]$.
  Opening the image gives an actual $u\in U$ with $F(u)=F(x)$.
  Joint closure forces $G(u)\ne G(x)$. [Excluded](src/dual_single_observation_domain.miz#L1099-L1135)
  uses this implication in both orientations. Every omitted point has at
  least one such witness, and retaining $U$ keeps that witness present.

## Saved comparison

The sole locked offline comparison on processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` and Base
`966bd357269e7e20ad62211fa444f634ef034749` returned exit 0, JSON success
and empty stderr. All seven input hashes were unchanged. The article SHA-256
is `c213dd8acd09e585a1f35b03c71ef50f5a31b1bf42dd7285bcbe31ab538efb2b`.
Static review covered 194 justifications with a maximum of six atoms.
The verifier provided no runtime atom trace.

Supplementary enumeration covered all domain sizes 0 through 4 and
codomain sizes 0 through 3. It checked 11,148 pairs of maps, 111,312
pair-representable choices of $U$ and 576,028 retaining domains.
In 79,920 choices of maps and $U$ the maximum was strictly smaller than $A$.
The saved comparison awaits independent audit and formal admission.
