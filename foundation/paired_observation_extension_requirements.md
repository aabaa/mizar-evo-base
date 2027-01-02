# Including one point and excluding another in a maximal observation domain

[PairedObservationExtensionRequirements](src/paired_observation_extension_requirements.miz#L280-L293)
is an original Base result for N13M01, 2 January 2027.

Keep total maps $F:A\to B$, $G:A\to C$ and $H:A\to B\times C$ with
the exact row law for $H=(F,G)$. Let $U\subseteq A$ be a preimage under
$H$. A domain $S\subseteq A$ succeeds when some $V_S\subseteq B$
satisfies $U\cap S=S\cap F^{-1}[V_S]$. Take a successful $D$ and distinct
$x,y\in A$. Maximality is by inclusion among successful subsets of $A$.
Write $J(S,T)$ for existence of such a maximal domain containing both
$S$ and $T$.

Let $Z_y$ consist of the points $z\in A$ with $F(z)=F(y)$ and opposite
membership in $U$. The fiber of $y$ is mixed exactly when $Z_y\ne\varnothing$.
For each $z\in Z_y$ put

$$
P(z)=J(D,\{x\})\land J(D,\{z\})\land J(\{x\},\{z\}).
$$

**A maximal successful extension of $D$ can include $x$ and exclude $y$
iff $Z_y\ne\varnothing$ and $P(z)$ holds for every $z\in Z_y$.**
Once mixedness is known, one arbitrary $z$ suffices. The pair witnesses
and their target sets may differ. The point $z$ may equal $x$.

## Why the choice is immaterial

A maximal domain $M$ meets the fiber of $y$ and retains the entire side
of any point $t$ it keeps there. For each $z\in Z_y$, exactly one of
$y,z$ lies on the side of $t$. Hence $y\notin M\iff z\in M$. This
identifies the very same solutions for every choice of $z$. A pure
fiber is compulsory, so the empty universal test cannot certify exclusion.

For example, take one constant $F$-fiber $\{x,y,w\}$, injective $G$,
$U=\{x,w\}$ and $D=\varnothing$. Both $z=x$ and $z=w$ give the same
solution $\{x,w\}$. If instead $U=\{x,y\}$, each singleton can extend
$D$ separately, yet $\{x\}$ and $\{w\}$ cannot extend together.

## Proof dependencies

The seven inputs permit a single candidate article. It rederives the
needed implications in the common context. The Git heads, published
sources and saved comparison inputs agree. The archive's
`preflight.json` maps the original lines to this article.

1. [#290, definitions](https://github.com/aabaa/mizar-evo-base/blob/b671b565aeb55b6eff120ada3670bdce7c3eb101/foundation/src/joint_maximal_observation_extension.miz#L273-L305)
   supply the bounded pool, agreement on mixed fibers and joint maximal
   existence at [207–233](src/paired_observation_extension_requirements.miz#L207-L233).
   The [pair theorem](https://github.com/aabaa/mizar-evo-base/blob/b671b565aeb55b6eff120ada3670bdce7c3eb101/foundation/src/joint_maximal_observation_extension.miz#L307-L321)
   requires bounded successful inputs. [PairRule](src/paired_observation_extension_requirements.miz#L2513-L2801)
   uses coherence at 2611–2613, proves pool success at 2746 and applies
   the inside-first completion at 2761–2766. Lines 2785–2794 supply an
   actual joint witness. The equivalence and intermediate implication
   are packaged together at 2800.
2. [#303, hypotheses and existence](https://github.com/aabaa/mizar-evo-base/blob/6e5c67fbcf3121f250ce4a4b78de7ce9c6ae7af0/foundation/src/three_observation_extension.miz#L316-L328)
   use the same observations and three bounded successful domains.
   [Triple](src/paired_observation_extension_requirements.miz#L2880-L3023)
   keeps $D$ fixed. Lines 2922, 2936 and 2950 extract all three
   agreements by #290. The first gives success of the pool at 2957.
   Lines 2995 and 3004 handle its two sources. Lines 3018–3022 apply
   #290 in reverse to the pool and the third input.
3. [UnitLaw and UnitSuccess](src/paired_observation_extension_requirements.miz#L2804-L2864)
   use the [unordered pair law](src/relations.miz#L8-L12) with equal
   arguments. Both singleton inputs satisfy the restricted test at
   2861–2863. Lines 3068 and 3288 instantiate it at $x,z$.
4. [Impure and Flip](src/paired_observation_extension_requirements.miz#L3100-L3218)
   use compulsory membership at 3117–3136 and maximality via whole
   sides at 3151. The retained witness comes from 3163–3173. Line 3185
   connects $z$ to it, and 3194 and 3207 apply the two side laws.
5. [Fixed](src/paired_observation_extension_requirements.miz#L3221-L3354)
   uses exclusion at 3256 and projects the same maximum to all three
   pairs at 3275–3277. Conversely 3300–3302 specialize #303 to
   $D,\{x\},\{z\}$. Lines 3322–3347 unpack the pool, recover exclusion
   and return that maximum. [Independent and Exact](src/paired_observation_extension_requirements.miz#L3356-L3429)
   compare any two choices through the same request at 3363–3369.
   The converse obtains an actual opposite point from mixedness at
   3392–3396 and applies the universal test to it at 3414–3422.

## Saved comparison

Base `966bd357269e7e20ad62211fa444f634ef034749`, processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`, verifier SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.

The sole locked offline comparison reported JSON success. Verifier and
wrapper exited 0 with empty stderr. The seven input hashes matched before
and after.

```text
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
b18a045c3b84e847d67b8953ec41db345d4c72fded664ae33b7b9e4a43f851f4  foundation/src/paired_observation_extension_requirements.miz
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
```

Static review traced all 619 justifications from the conclusion.
The maximum was six atoms. The verifier emits no runtime atom trace.

Supplementary enumeration covered every partition into $F$-fibers on
zero through five labeled points, with injective $G$, all $U$, all
successful $D$ and all distinct ordered $x,y$. Of 816,928 requests,
152,912 were solvable. There were 518,560 pure-fiber cases and 62,500
cases with multiple opposite points. Each of the three pair tests was
the sole failing test in some instance.

Comparison closed. Independent audit pending. No replay, admission, pin
or merge.
