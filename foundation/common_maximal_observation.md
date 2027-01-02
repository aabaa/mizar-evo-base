# Points common to all maximal observation domains

[CommonMaximalObservation](src/common_maximal_observation.miz#L209-L220)
is an original Base result for [N8M01, item 1](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8297347272).

Let $F:A\to B$ and $G:A\to C$ be total maps with the supplied pair map
$H(x)=(F(x),G(x))$. Assume $U\subseteq A$ and $U=H^{-1}[W]$ for some
$W\subseteq B\times C$. A domain $D\subseteq A$ succeeds if some
$V\subseteq B$ gives $U\cap D=D\cap F^{-1}[V]$.
[Maximality](src/common_maximal_observation.miz#L124-L131) means success
and no strictly larger successful domain in $A$. Each extension may have
its own target. There is no requirement to retain $U$.

## Comparing two maximal domains

Fix any nonempty fiber $K$ of $F$. Each of $D\cap K$ and $E\cap K$
is one whole nonempty side, either $K\cap U$ or $K\setminus U$.

| Choices on $K$ | Traces of $D$ and $E$ |
| --- | --- |
| Same side | The two traces coincide and are nonempty. |
| Different sides | The two traces are disjoint and their union is $K$. |

The [formal comparison](src/common_maximal_observation.miz#L197-L207)
indexes the fiber by any $x\in K$ and requires both traces to be inhabited.
Take any retained witnesses $y\in D\cap K$ and $z\in E\cap K$.
For every $t\in K$, uniqueness of the output at $x$ puts $t$ over the
same value as each witness. The [whole-side rule](src/common_maximal_observation.miz#L1535-L1556)
then makes $t\in D$ equivalent to $t$ agreeing with $y$ about membership
in $U$, and likewise for $E$ and $z$. Comparing the two Boolean tests
[gives both cases](src/common_maximal_observation.miz#L1623-L1686).
Two domains can agree on one fiber and differ on another.

## Which points must remain?

A [pure fiber](src/common_maximal_observation.miz#L156-L169) lies entirely
in $U$ or entirely outside it. For $x\in A$ this means that no $y\in A$
sharing its output has opposite membership in $U$. Let $P$ comprise the
points of pure fibers. The [two bounded constructions](src/common_maximal_observation.miz#L171-L181) are

$$
D_{\rm in}=P\cup U,\qquad D_{\rm out}=P\cup(A\setminus U).
$$

Both take every pure fiber in full. On a mixed fiber the first takes all
inside points, the second all outside points. The first agrees with the
retention domain of #237 since an outside point is pure exactly when its
output is absent from $F[U]$.

[Priority](src/common_maximal_observation.miz#L1721-L1831) proves maximality
for any domain that keeps pure points and takes exactly one endpoint of
every equal-output pair of opposite membership. Such a domain has no
internal disagreement, so it succeeds. Each omitted point has an opposite
partner in $A$, and splitting the pair puts that partner in the domain.
Consequently the point is blocked. [Both endpoints of a crossing](src/common_maximal_observation.miz#L1688-L1717)
have a mixed fiber, so [inside first](src/common_maximal_observation.miz#L1833-L1895)
and [outside first](src/common_maximal_observation.miz#L1897-L1959)
each satisfy the test.

Now [any omission from a maximal domain](src/common_maximal_observation.miz#L1961-L2025)
has a blocker there, hence also in $A$. This forces every pure point.
Conversely, [a compulsory point belongs to both constructed maxima](src/common_maximal_observation.miz#L2027-L2056).
Their intersection is exactly $P$. Thus for each $x\in A$,

$$
(\forall D\subseteq A,\ D\text{ maximal}\Rightarrow x\in D)
\quad\Longleftrightarrow\quad x\in P.
$$

This uses only bounded membership tests and local witnesses. No choice
function or set of all maximal domains is needed. When $A$ is empty,
both constructions are empty and maximal. When every fiber is pure,
both equal $A$.

## Prior proof use

The fixed seven inputs allow one candidate article. The relevant native
proofs are rederived in its scope. The saved publications and comparison
inputs agree at the two heads below. The [graph and target definitions](src/common_maximal_observation.miz#L7-L94)
and [hypotheses](src/common_maximal_observation.miz#L210-L213) preserve
the graph bounds, totality, uniqueness, exact pair rows, bound on $U$ and
existential pair target of both sources.

| Published lines | Local derivation and applications |
| --- | --- |
| [#237, 3–95 and 112–115](https://github.com/aabaa/mizar-evo-base/blob/3fe3c056e21fd2365a28812fe1a06cfba68c16d0/foundation/src/observation_removal_restricted_domain.miz#L3-L115) | Lines 3–95 and 210–213. Both endpoints of a surviving obstruction must remain in the restricted domain. |
| [#237, 120–705](https://github.com/aabaa/mizar-evo-base/blob/3fe3c056e21fd2365a28812fe1a06cfba68c16d0/foundation/src/observation_removal_restricted_domain.miz#L120-L705) | [221–806](src/common_maximal_observation.miz#L221-L806). Restricted at 909 and JointRows at 938 turn the obstruction test into agreement on restricted fibers. TestDomain supplies success at 1771 and enters the classification at 1081, 1221 and 1267. |
| [#243, 3–164](https://github.com/aabaa/mizar-evo-base/blob/818c8cf40dac7a99c7178142163054daac54d734/foundation/src/maximal_single_observation_domains.miz#L3-L164) | Lines 3–155, 210–213 and [1071–1074](src/common_maximal_observation.miz#L1071-L1074). The domain bound is required for every application. |
| [#243, 165–1013](https://github.com/aabaa/mizar-evo-base/blob/818c8cf40dac7a99c7178142163054daac54d734/foundation/src/maximal_single_observation_domains.miz#L165-L1013) | [221–1069](src/common_maximal_observation.miz#L221-L1069), including the shared #237 argument. Together at 1645 and 1670 connects the arbitrary fiber point with each retained witness. |
| [#243, 1014–1471](https://github.com/aabaa/mizar-evo-base/blob/818c8cf40dac7a99c7178142163054daac54d734/foundation/src/maximal_single_observation_domains.miz#L1014-L1471) | [1076–1533](src/common_maximal_observation.miz#L1076-L1533). Classification gives whole sides at 1576 and 1591, sufficiency of success plus blocking at 1828 and necessity of blocking at 1984. Lines 2042 and 2051 apply the two proved maximalities. |

## Saved comparison

The sole locked offline comparison returned exit 0, JSON success and empty
stderr. Base was `966bd357269e7e20ad62211fa444f634ef034749`, processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` and verifier SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
All seven input hashes were unchanged.

```text
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
4eb172cfbe819b41a1c9765a8270c8e5e26e1e69c8df0c80069561032ee54d9f  foundation/src/common_maximal_observation.miz
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
```

Static review covered 361 justifications with a six-atom maximum. A draft
step was split before freezing. The verifier emits no runtime atom trace.
Supplementary enumeration for input sizes 0–4 and both output sizes 0–3
covered 11,148 map pairs, 111,312 pair preimages, 1,705,344 domains and
318,312 ordered pairs of maximal domains. In 125,184 ordered pairs both
comparison cases occurred on different fibers.

Independent saved-evidence review is pending. No admission, pin or merge.
