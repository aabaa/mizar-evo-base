# Where can the second observation be dropped?

[ObservationRemovalRestrictedDomain](src/observation_removal_restricted_domain.miz#L111-L119)
is an original Base result for [N6M03, item 3](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8294618564).
Let $F:A\to B$ and $G:A\to C$ be total maps with supplied pair map
$H(x)=(F(x),G(x))$. Assume $U\subseteq A$ is the preimage under $H$
of some subset of $B\times C$.

For every supplied $D\subseteq A$, the following are equivalent.

* There exists $V\subseteq B$ such that $U\cap D=\{x\in D:F(x)\in V\}$.
* No $u\in U\cap D$ and $x\in D\setminus U$ satisfy both
  $F(u)=F(x)$ and $G(u)\ne G(x)$.

Among successful domains containing **all** of $U$, the greatest is

$$
M=U\cup\{x\in A:F(x)\notin F[U]\}.
$$

The target $V=F[U]$ works on $M$. Every successful domain retaining $U$
is contained in $M$, and the same target works on every $D$ with
$U\subseteq D\subseteq M$.

## Why the target depends on the domain

Suppose $A=\{a,b,c\}$ with pair values $(0,0),(0,1),(1,0)$ respectively,
and $U=\{a\}$. On $D=\{b,c\}$ the crossing $(a,b)$ has lost its first
endpoint. The empty target works, whereas $F[U]=\{0\}$ would select $b$.
If $a$ must remain, $b$ must go and $c$ may stay. The greatest domain
is $\{a,c\}$.

## Proof

[Cover and Criterion](src/observation_removal_restricted_domain.miz#L125-L351)
use the original graph pointwise. For $T\subseteq S$, representation on
$S$ implies that any point in $S$ sharing an output with a member of $T$
belongs to $T$, by uniqueness of the output. Conversely, totality puts
every member over a value in the bounded image $F[T]$. Each value in that
image has a witness in $T$, so closure under shared outputs gives the
reverse inclusion. Thus $F[T]$ itself works whenever any target works.
[RestrictedTest](src/observation_removal_restricted_domain.miz#L495-L538)
obtains totality on $D$ from $D\subseteq A$. Edges outside $D$ remain
in the graph and never enter the restricted preimage.

[JointRows](src/observation_removal_restricted_domain.miz#L359-L465)
applies closure to $H$. Sharing both values forces a shared pair output,
so no such pair can cross from $U$ to its exterior. Now take $T=U\cap D$.
If closure fails in $D$, the internal and external inputs share an
$F$-value. Since the external input is in $D$, it lies outside $U$.
The two $G$-values must differ. Conversely any surviving crossing violates
closure, proving [both directions](src/observation_removal_restricted_domain.miz#L540-L705).
Both endpoints are tested in $D$ and the exterior test uses the original $U$.

When $U\subseteq D$, the trace is $U$. By
[ImageTest and Limited](src/observation_removal_restricted_domain.miz#L708-L782),
every successful $D$ uses $F[U]$ as a possible target. Hence any point of
$D$ above $F[U]$ belongs to $U$, giving $D\subseteq M$.
[Realized and Greatest](src/observation_removal_restricted_domain.miz#L784-L877)
show $U\subseteq M\subseteq A$ and $U=M\cap F^{-1}[F[U]]$ directly.
The argument includes empty domains and empty or full $U$. Neither
injectivity nor a particular cardinality is required.

## Parent and local derivations

The comparison uses the six common files and one article. The needed
parts of [Base #233](https://github.com/aabaa/mizar-evo-base/pull/233)
are rederived locally at the following lines. The only additional set
description [greatest_domain](src/observation_removal_restricted_domain.miz#L96-L102)
separates points of $A$ using the existing image and inverse image.

| Saved #233 at 94479ee | Local proof | Use |
| --- | --- | --- |
| [6–40, 53–90, 106–109](https://github.com/aabaa/mizar-evo-base/blob/94479ee2532511d2d9a9c2f75c79c7b3e0a3f136/foundation/src/observation_removal_obstructions.miz#L6-L109) | [7–88, 112–115](src/observation_removal_restricted_domain.miz#L7-L115) | Same graph bounds, totality, uniqueness, pair rows, common values, saturation, images, guarded target, contrast and hypotheses. |
| [120–320](https://github.com/aabaa/mizar-evo-base/blob/94479ee2532511d2d9a9c2f75c79c7b3e0a3f136/foundation/src/observation_removal_obstructions.miz#L120-L320) | [125–351](src/observation_removal_restricted_domain.miz#L125-L351), [495–538](src/observation_removal_restricted_domain.miz#L495-L538) | Separate the input bound from the graph, and retain the canonical image equality. |
| [322–365](https://github.com/aabaa/mizar-evo-base/blob/94479ee2532511d2d9a9c2f75c79c7b3e0a3f136/foundation/src/observation_removal_obstructions.miz#L322-L365), [489–581](https://github.com/aabaa/mizar-evo-base/blob/94479ee2532511d2d9a9c2f75c79c7b3e0a3f136/foundation/src/observation_removal_obstructions.miz#L489-L581) | [353–492](src/observation_removal_restricted_domain.miz#L353-L492) | Recover the codomain bound for a shared edge and the pair closure used at line 620. |
| [372–487, 582–598](https://github.com/aabaa/mizar-evo-base/blob/94479ee2532511d2d9a9c2f75c79c7b3e0a3f136/foundation/src/observation_removal_obstructions.miz#L372-L598) | [90–94](src/observation_removal_restricted_domain.miz#L90-L94), [540–705](src/observation_removal_restricted_domain.miz#L540-L705) | Specialize the retained-component argument to $F$ and require both endpoints in $D$. |

## Saved comparison

The sole locked, offline verification returned exit 0, JSON success and
empty stderr. Base was fixed at `966bd357269e7e20ad62211fa444f634ef034749`,
processor at `b909a5faba5cb31877c17e0d6f6359db3972eb55` and verifier SHA-256 at
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
The seven input hashes matched before and after.

```text
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
0ea3691150251241c80ba099410409362ed84bfcb3bb0856b740979688c9678c  foundation/src/observation_removal_restricted_domain.miz
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
```

Static review covered 146 justifications with a maximum of six atoms.
The verifier emits no runtime atom trace. Supplementary enumeration over
input sizes 0 through 4 and both output sizes 0 through 3 covered 11,148
map pairs, 111,312 pair-representable choices of $U$ and 1,705,344
restrictions. Of these, 576,028 retained all of $U$. The union of the
successful domains retaining $U$ equaled $M$ in every case.

Independent review of the saved evidence is pending. Formal admission
and existing holds are unchanged.
