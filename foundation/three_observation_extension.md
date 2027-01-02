# Joint maximal extensions of three observation domains

[ThreeObservationExtension](src/three_observation_extension.miz#L316-L333)
is an original Base result for N12M04, 2 January 2027.

Let $F:A\to B$ and $G:A\to C$ be total, $H=(F,G)$, and let
$U\subseteq A$ be a preimage under $H$. A domain $X\subseteq A$
succeeds if $U\cap X=X\cap F^{-1}[V_X]$ for some $V_X\subseteq B$.
Take three successful domains $D,E,T$ with the same $F,U$.
For each pair suppose there is an inclusion-maximal successful
domain containing both. The three witnesses and their targets may differ.

**There is a maximal successful domain containing all three.**
Write $R=D\cup E$, $S=R\cup T$, and $\mathcal J$ for the family of
all such domains. On a mixed $F$-fiber $K$ the sides $I=K\cap U$
and $O=K\setminus U$ are both nonempty. Each input meeting $K$
adopts the side containing its points. Pairwise existence forces
all these choices to agree.

| Fiber $K$ | Trace of a member of $\mathcal J$ | Forced points | Possible points |
| --- | --- | --- | --- |
| Pure | $K$ | $K$ | $K$ |
| Mixed, $S$ meets $I$ | $I$ | $I$ | $I$ |
| Mixed, $S$ meets $O$ | $O$ | $O$ | $O$ |
| Mixed, all three miss $K$ | $I$ or $O$ | $\varnothing$ | $K$ |

Let $P,Q$ complete $S$ with the inside and outside defaults on
untouched fibers. Both belong to $\mathcal J$. The
[pointwise bounds](src/three_observation_extension.miz#L220-L270) give

$$
\bigcap_{M\in\mathcal J}M=\operatorname{extension\_core}(A,S,B,F,U)=P\cap Q,
\qquad
\bigcup_{M\in\mathcal J}M=\operatorname{extension\_union}(A,S,B,F,U)=P\cup Q.
$$

The joint extension is **unique iff the bounds coincide**, equivalently
iff every mixed fiber meets at least one of $D,E,T$. On a missed mixed
fiber the possible points cannot all be included at once. Pure fibers
need no contact, so with no mixed fibers the only answer is $A$, even
for $A=\varnothing$.

For example, let the fibers be $\{a,a'\},\{b,b'\},\{c,c'\}$,
take $U=\{a,b,c\}$ and let $G$ distinguish the two points in each
fiber. Set $D=\{a\}$, $E=\{b'\}$, $T=\{c\}$. Each pair has two
maximal extensions. The three together have just $\{a,b',c\}$.
Choosing $\{a,b',c'\}$ for the first pair would prevent adding $T$.
This is why the proof combines the inputs before choosing a completion.

## How the proof uses the two earlier results

The seven inputs allow one candidate article. It shares the derivation of
the needed results from [#290](https://github.com/aabaa/mizar-evo-base/blob/b671b565aeb55b6eff120ada3670bdce7c3eb101/foundation/src/joint_maximal_observation_extension.miz#L307-L321)
and [#276](https://github.com/aabaa/mizar-evo-base/blob/28032a47c463fc1a06f7984e42e575dfc02864c0/foundation/src/observation_extension_bounds.miz#L249-L266).
The Git sources, published articles and saved comparison inputs match.
The archive records the corresponding source ranges in `preflight.json`.

1. [PairRule](src/three_observation_extension.miz#L3463-L3755)
   derives the #290 equivalence and keeps the intermediate success of
   the union. Necessity uses coherence of the joint witness at 3561.
   The crossing itself proves mixedness at 3605. The four possible
   sources of two points at 3684 give success at 3696. Conversely,
   lines 3711–3749 apply the single-domain construction and lift its
   inside-first witness to a joint maximum.
2. [Three pair instances](src/three_observation_extension.miz#L3757-L3829)
   use necessity at 3793, 3807 and 3821. The first pair gives success
   of $R$ at 3828. For $x\in R$ and $y\in T$ sharing a mixed fiber,
   [Compatible](src/three_observation_extension.miz#L3830-L3880)
   splits $x\in D$ or $x\in E$ and applies the other two agreements
   at 3866 and 3875. [Combined](src/three_observation_extension.miz#L3883-L3896)
   now uses #290 in the sufficient direction for $R,T$.
3. [Three and Family](src/three_observation_extension.miz#L3899-L3929)
   identify the whole family over $R,T$ both with the simultaneous
   maxima over $D,E,T$ and with the maximal extensions of $S$.
   [Split and Coverage](src/three_observation_extension.miz#L3932-L4014)
   apply the contact law twice, at 3942 and 3953, and transfer both
   directions of the mixed-fiber condition.
4. [Single](src/three_observation_extension.miz#L2024-L3205)
   recovers #276 for any bounded successful input. Lines 2796 and 2805
   use the same point on a touched fiber. Lines 2990–2997 specialize
   universal membership to both completions, and 3007 and 3017 use them
   as existential witnesses. Lines 3032–3042 close the two bounds.
   [Result](src/three_observation_extension.miz#L4016-L4041)
   obtains the success of $S$ at 4024 and applies Single directly to
   $S$ at 4036–4038, including uniqueness by contact and by equality.

## Saved comparison

Base `966bd357269e7e20ad62211fa444f634ef034749`, processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`, verifier SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.

The first and only locked offline comparison returned JSON success.
Verifier and wrapper both exited 0 with empty stderr. All seven inputs
matched before and after.

```text
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
7eafaeadd9c2d6ef64b5526035609e2c192c68efd9aa9d9292a94f5ca1af1e0d  foundation/src/three_observation_extension.miz
```

Static review traced 726 justifications with a maximum of six atoms.
The verifier emits no runtime atom trace. Separate finite checks covered
284,516,376 ordered triples of successful domains, counting map labelings
for input sizes 0–4 and both output sizes 0–3. Of these, 32,075,280
had no joint maximum, 250,282,752 had one and 2,158,344 had multiple.
In a separate six-point example with three mixed fibers, 48 of 19,683
triples had a unique joint extension with every pair still nonunique.

Comparison closed. Independent audit pending. No replay, admission,
pin or merge.
