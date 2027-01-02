# Joint maximal extensions of two observation domains

[JointMaximalObservationExtension](src/joint_maximal_observation_extension.miz#L307-L321)
is an original Base result for N11M06, 2 January 2027.

**Two individually successful domains have a common maximal successful
extension exactly when they adopt the same side of every mixed fibre
they both meet.** When they do, the extension is unique exactly when
every mixed fibre meets at least one of the two domains.

## Setting

Keep the total maps $F:A\to B$, $G:A\to C$, the total pair map
$H=(F,G):A\to B\times C$ with its exact row law, and $U\subseteq A$
representable as an inverse image under $H$. A domain $T\subseteq A$
succeeds if some $V\subseteq B$ satisfies $U\cap T=T\cap F^{-1}[V]$.
Both $D$ and $E$ succeed for this same $F,U$. The targets may differ.
Maximality is by inclusion among successful subsets of $A$, and
uniqueness refers to domains.

Write $S=D\cup E$. On a nonempty $F$-fibre $K$, put $I=K\cap U$
and $O=K\setminus U$. A mixed fibre has both sides nonempty.
Each successful input meeting it determines a side by any one of
its points. [Agreement](src/joint_maximal_observation_extension.miz#L280-L293)
compares every $x\in D$ and $y\in E$ with the same output on a mixed
fibre. The points may be distinct even when the domains are disjoint.

## All joint maxima and their bounds

Assume agreement. Every joint maximum has the traces in the second
column, and every subset of $A$ with these traces is a joint maximum.
The two remaining columns give the forced and possible points.

| Fibre | Trace of a joint maximum | Intersection | Union |
| --- | --- | --- | --- |
| Pure | $K$ | $K$ | $K$ |
| Mixed, $S$ meets $I$ | $I$ | $I$ | $I$ |
| Mixed, $S$ meets $O$ | $O$ | $O$ | $O$ |
| Mixed, $S$ misses $K$ | either $I$ or $O$ | $\varnothing$ | $K$ |

Let $P$ and $Q$ be the [two completions](src/joint_maximal_observation_extension.miz#L171-L210)
of $S$ with the inside-first and outside-first defaults, respectively.
On a touched fibre both take every point compatible with $S$. On a
missed fibre they use their respective defaults. For the nonempty
family $\mathcal J$ of joint maxima the [pointwise laws](src/joint_maximal_observation_extension.miz#L220-L247)
give

$$
\bigcap_{M\in\mathcal J} M = \operatorname{extension\_core}(A,S,B,F,U)=P\cap Q,
\qquad
\bigcup_{M\in\mathcal J} M = \operatorname{extension\_union}(A,S,B,F,U)=P\cup Q.
$$

Possibility is pointwise. On a missed mixed fibre the union contains
both sides and fails the observation test. The intersection omits the
whole fibre and can be enlarged. The bounds coincide exactly in the
unique case. With no mixed fibres the only joint maximum is $A$,
including when $A$ is empty.

For example, take fibres $\{a,b\}$ and $\{c,d\}$, with $U=\{a,c\}$
and $G$ injective. Starting from $D=\{a\}$ and $E=\{d\}$ forces
$\{a,d\}$ uniquely, although either domain alone leaves a choice.
Replacing $E$ by $\{b\}$ gives individually successful disjoint inputs
with no joint extension.

## Proof and use of the published results

The seven-file comparison has one candidate article. It derives the
two published results locally, sharing their common proof. The Git,
published and saved input copies matched for both heads. The comparison
packet records source ranges in `preflight.json`.

1. [#268, lines 227–234](https://github.com/aabaa/mizar-evo-base/blob/31325d62dac22b81e473b192276f83bf0849370d/foundation/src/maximal_observation_extension.miz#L227-L234)
   and [#276, lines 250–266](https://github.com/aabaa/mizar-evo-base/blob/28032a47c463fc1a06f7984e42e575dfc02864c0/foundation/src/observation_extension_bounds.miz#L250-L266)
   supply the hypotheses at lines 308–312. Line 313 repeats the same
   success test for $E$. The [restricted test](src/joint_maximal_observation_extension.miz#L1002-L1124)
   uses the pair hypothesis at 1010 and 1039. Equal outputs must agree
   on membership in $U$ within any successful domain.
2. [Family](src/joint_maximal_observation_extension.miz#L3235-L3349)
   proves that containing the bounded union is equivalent to containing
   both inputs. It applies the whole-side characterization at 3340.
   [Necessity](src/joint_maximal_observation_extension.miz#L3351-L3420)
   takes both points into a common successful witness at 3413–3415.
3. [PoolSuccess](src/joint_maximal_observation_extension.miz#L3422-L3549)
   proves the prerequisite for using either prior result on $S$. A
   disagreement itself witnesses a mixed fibre at 3457. The cases
   $D,D$ and $E,E$ use individual success at 3503 and 3512. The two
   cross cases use agreement and symmetry at 3520 and 3528–3534.
   Line 3548 applies the reverse restricted test.
4. [Single](src/joint_maximal_observation_extension.miz#L2011-L2016)
   retains #268's success guard. Its [construction](src/joint_maximal_observation_extension.miz#L2163-L2469)
   applies the two maximal defaults at 2459 and 2468. The
   [contact criterion](src/joint_maximal_observation_extension.miz#L2515-L2727)
   uses a retained witness at 2620 and 2629 and the two opposite
   decisions on any missed mixed fibre at 2665–2722.
5. [The bounds from #276](src/joint_maximal_observation_extension.miz#L2730-L3031)
   compare the same witness at 2784 and 2793. Line 2985 applies
   universal membership to both completions. Lines 2995 and 3005
   take them as existential witnesses. Lines 3190–3192 collect the
   [full conclusion](src/joint_maximal_observation_extension.miz#L255-L271)
   including uniqueness by equality of bounds, together with #268's
   uniqueness by contact.
6. [Contact and Coverage](src/joint_maximal_observation_extension.miz#L3551-L3704)
   split and recombine actual witnesses of fibre contact. In
   [Result and Sufficient](src/joint_maximal_observation_extension.miz#L3706-L3769),
   lines 3714–3723 apply both prior results to $S$ with its proved
   bound and success. Lines 3736–3760 use the inside-first completion
   as an explicit joint witness. This establishes existence before any
   uniqueness claim is used for the joint family.

## Saved comparison

Base `966bd357269e7e20ad62211fa444f634ef034749`, processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`, verifier SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
The sole locked offline comparison returned JSON success. Verifier and
wrapper both exited 0 with empty stderr. All seven hashes were unchanged.

```text
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
f439000a5ed0585714b7e1531f11c3591823b52803c0ef01d50b581372315826  foundation/src/joint_maximal_observation_extension.miz
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
```

Static review covered 675 justifications with a maximum of six atoms.
The verifier emits no runtime atom trace. Supplementary enumeration
for input sizes 0–4 and both output sizes 0–3 counted 19,874,040
ordered pairs of successful domains across the eligible maps and
pair preimages. Of these, 1,494,384 had no joint maximum, 17,781,120
had one, and 598,536 had more than one. Both bounds matched direct
scans of the maximal supersets in every compatible case.

Comparison closed. Independent saved-evidence audit pending.
No replay, admission, pin or merge.
