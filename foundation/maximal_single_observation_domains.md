# Maximal domains for one observation

[MaximalSingleObservationDomains](src/maximal_single_observation_domains.miz#L156-L164)
is an original Base result for [N7M02, item 2](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8295957840).
Let $F:A\to B$ and $G:A\to C$ be total maps. Supply the pair map
$H(x)=(F(x),G(x))$ and assume $U=H^{-1}[W]$ for some $W\subseteq B\times C$.

Call $D\subseteq A$ successful if some $V\subseteq B$ satisfies

$$
U\cap D=\{x\in D:F(x)\in V\}.
$$

The target may change with $D$. [Maximality](src/maximal_single_observation_domains.miz#L124-L131)
requires success and says that every successful $E$ with $D\subseteq E\subseteq A$
satisfies $E\subseteq D$. The following are equivalent.

1. $D$ is inclusion-maximal.
2. $D$ is successful and every $p\in A\setminus D$ has a counterpart
   $y\in D$ with $F(p)=F(y)$ and exactly one of $p,y$ in $U$.
3. For each nonempty fiber $K=F^{-1}[\{b\}]$, $D\cap K$ is one of
   $K\cap U$ and $K\setminus U$, and the chosen side is nonempty.

Thus a fiber lying entirely on one side must be taken in full. On a mixed
fiber either side works. The [formal statement of condition 3](src/maximal_single_observation_domains.miz#L133-L147)
indexes attained fibers by inputs. Each fiber must meet $D$, and for every
retained $y$ in it, a point belongs to $D$ exactly when it has the same
$U$-membership as $y$. This formulation needs no choice function. For
$A=\varnothing$ the unique domain is maximal.

## Proof

[The restricted test](src/maximal_single_observation_domains.miz#L845-L967)
says a domain succeeds exactly when all its equal-$F$ pairs agree on
membership in $U$. Indeed, a disagreement would have different $G$-values
by the pair hypothesis, giving a surviving obstruction. Conversely every
such obstruction contains a disagreement. When the test succeeds,
$F[U\cap D]$ is a target.

[Adjoin an unblocked point](src/maximal_single_observation_domains.miz#L1022-L1182).
Old pairs agree by success, mixed pairs agree because the new point has
no opposite counterpart, and the new point agrees with itself. The
enlargement therefore succeeds, contradicting maximality. Conversely,
[any successful extension](src/maximal_single_observation_domains.miz#L1184-L1234)
would retain the counterpart of each added point. The two would
[violate agreement](src/maximal_single_observation_domains.miz#L969-L1012).
This rules out arbitrary strict extensions.

[Fill the chosen side](src/maximal_single_observation_domains.miz#L1236-L1386).
For each input, either it witnesses that its fiber is met or its counterpart
does. Fix a retained $y$ in that fiber. Every retained point agrees with
$y$. Any omitted point $x$ has a retained counterpart $z$. Since $y,z$
both share the output of $x$, [uniqueness at $x$](src/maximal_single_observation_domains.miz#L753-L841)
puts them over the same value. They agree, so $x$ is opposite to $y$.
[Conversely](src/maximal_single_observation_domains.miz#L1388-L1471),
taking a whole nonempty side gives agreement inside $D$, hence success.
Each omitted point has a counterpart on the chosen side.

## Greatest versus maximal

Take $A=\{a,b,c\}$ with pair outputs $(0,0),(0,1),(0,1)$ respectively
and $U=\{a\}$. There are two incomparable maximal domains,
$\{a\}$ and $\{b,c\}$. The empty target works for the second, which
discards all of $U$. The singleton $\{b\}$ succeeds but can still add $c$.

A greatest successful domain would contain every singleton, hence would
be $A$. It exists exactly when no fiber is mixed. Requiring $U\subseteq D$
as in the optimization part of #237 forces the inside choice on each
mixed fiber and gives the greatest domain under that extra constraint.
The theorem above imposes no such constraint.

## Prior results used in the proof

The seven inputs allow one candidate article alongside six common files.
The needed arguments are rederived locally. Both saved publications have
the same graph bounds, totality, uniqueness, pair rows, $U\subseteq A$
and existential pair target as [lines 7–94](src/maximal_single_observation_domains.miz#L7-L94)
and [157–160](src/maximal_single_observation_domains.miz#L157-L160).

| Published source | Local derivation and use |
| --- | --- |
| [#233, 489–581](https://github.com/aabaa/mizar-evo-base/blob/94479ee2532511d2d9a9c2f75c79c7b3e0a3f136/foundation/src/observation_removal_obstructions.miz#L489-L581) | [404–510](src/maximal_single_observation_domains.miz#L404-L510) uses pair saturation and the two row identities. JointRows at [665](src/maximal_single_observation_domains.miz#L662-L674) and [882](src/maximal_single_observation_domains.miz#L879-L898) forces the dropped observation to distinguish an equal-$F$ crossing. |
| [#237, 125–351](https://github.com/aabaa/mizar-evo-base/blob/3fe3c056e21fd2365a28812fe1a06cfba68c16d0/foundation/src/observation_removal_restricted_domain.miz#L125-L351) | [170–396](src/maximal_single_observation_domains.miz#L170-L396) derives the saturation test and canonical target. Criterion applies to $H$ at 433 and to the original $F$ on a smaller input bound at 580. |
| [#237, 495–705](https://github.com/aabaa/mizar-evo-base/blob/3fe3c056e21fd2365a28812fe1a06cfba68c16d0/foundation/src/observation_removal_restricted_domain.miz#L495-L705) | [540–750](src/maximal_single_observation_domains.miz#L540-L750) tests both endpoints in the restricted domain. [853–966](src/maximal_single_observation_domains.miz#L853-L966) converts this to agreement. TestDomain is instantiated at 1019 for $D$, 1159 for the insertion and 1205 for an arbitrary extension. |

## Saved comparison

The sole locked, offline verification returned exit 0, JSON success and
empty stderr. Base was fixed at `966bd357269e7e20ad62211fa444f634ef034749`, processor at `b909a5faba5cb31877c17e0d6f6359db3972eb55` and
the verifier SHA-256 at `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`. The seven input hashes matched before
and after.

```text
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
714508bc9a1e01cb987bfe42506f57a9e7d59de0407c9ee2d8f3fb6d7635f402  foundation/src/maximal_single_observation_domains.miz
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
```

Static review covered 253 justifications with a maximum of six atoms.
The verifier emits no runtime atom trace. Supplementary enumeration for
input sizes 0 through 4 and both output sizes 0 through 3 covered 11,148
map pairs, 111,312 pair preimages and 1,705,344 domains. Of 172,632 maximal
cases, 61,320 omitted at least one point of $U$. In 113,976 unsuccessful
cases every outside point was blocked, illustrating the need for success
in condition 2.

Independent saved-evidence review is pending. Formal admission and
existing holds are unchanged.
