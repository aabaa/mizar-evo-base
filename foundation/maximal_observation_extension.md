# Maximal extensions of a partial observation domain

[MaximalObservationExtension](src/maximal_observation_extension.miz#L226-L234)
is an original Base result for the direct owner request N9M05 of 2 January 2027.

Let $F:A\to B$ and $G:A\to C$ be total maps, with the supplied pair map
$H(x)=(F(x),G(x))$. Suppose $U\subseteq A$ is the inverse image under
$H$ of a subset of $B\times C$. A domain $S\subseteq A$ succeeds if
some $V\subseteq B$ satisfies $U\cap S=S\cap F^{-1}[V]$.

**Every successful $D$ has a maximal successful extension. It is unique
exactly when $D$ meets every mixed fiber of $F$.** A fiber is mixed if
it contains points both in and outside $U$. We order domains by inclusion.
Every larger domain may use its own target $V$. Uniqueness concerns the
domain, even if several targets work.

## Two explicit extensions

For a nonempty fiber $K$, write $I=K\cap U$ and $O=K\setminus U$.
The following table gives the entire trace of each extension on $K$.

| Condition | Inside first | Outside first |
| --- | --- | --- |
| $D$ meets $I$ | $I$ | $I$ |
| $D$ meets $O$ | $O$ | $O$ |
| $D$ misses $K$ and both sides are inhabited | $I$ | $O$ |
| $D$ misses $K$ and one side is empty | $K$ | $K$ |

For example, take fibers $\{a,b,c\}$ and $\{d,e\}$, with
$U=\{a,d\}$ and $D=\{b\}$. An injective $G$ makes $U$ pair
representable. Both extensions must add $c$ and omit $a$. Inside first
gives $\{b,c,d\}$ and outside first gives $\{b,c,e\}$. Starting with
$\{b,e\}$ instead forces the latter extension.

The [bounded definition](src/maximal_observation_extension.miz#L197-L205)
takes a default domain $P$. For $x\in A$ let $K_x$ be its fiber. If
$K_x$ meets $D$, keep $x$ exactly when no point of $K_x\cap D$ disagrees
with $x$ about membership in $U$. Otherwise copy membership in $P$.
Use [the two defaults](src/maximal_observation_extension.miz#L171-L181)
$U\cup Q$ and $(A\setminus U)\cup Q$, where $Q$ is the set of all
points on pure fibers. These membership tests define subsets of $A$
without a choice function.

## Why the construction works

1. [Agreement on D](src/maximal_observation_extension.miz#L1924-L1942)
   follows from success. For any $y\in D\cap K_x$, if $x$ disagrees
   with $y$, then $y$ blocks $x$. Conversely, any blocker in $D$
   agrees with $y$ by single-valuedness of $F$ and agreement on $D$.
   Thus the [touched test](src/maximal_observation_extension.miz#L1944-L2013)
   takes exactly the side containing $y$. Using $x$ itself as witness
   [retains every point of D](src/maximal_observation_extension.miz#L2093-L2144).
2. [Missing D is constant along a fiber](src/maximal_observation_extension.miz#L2015-L2069).
   For any maximal default $P$, a touched fiber retains its witness from
   $D$ and an untouched fiber retains a witness from $P$. This proves
   [coverage](src/maximal_observation_extension.miz#L2145-L2231).
   On a touched fiber compare both points against the same witness from
   $D$. On an untouched fiber use the whole side of $P$. The resulting
   [whole-side property proves maximality](src/maximal_observation_extension.miz#L2232-L2359).
3. When every mixed fiber is touched, [any two maximal extensions](src/maximal_observation_extension.miz#L2424-L2550)
   agree on each mixed fiber by the same retained point of $D$. Each
   contains every pure point. Both are bounded by $A$, so extensionality
   gives equality. The two constructed extensions already supply existence.
4. Conversely, [uniqueness forces the two constructions to agree](src/maximal_observation_extension.miz#L2552-L2631).
   At any point of an untouched mixed fiber their tests reduce to
   $x\in U$ and $x\notin U$. This contradiction forces contact.

For $D=\varnothing$ the constructions recover the two defaults. If all
fibers are pure the unique extension is $A$, including when $A$ is empty.

## Established conditions used

The seven-file comparison has room for one candidate article. It derives
the relevant results locally from the published definitions. The saved
publication and the frozen proof input matched at each head. The
[map and pair hypotheses](src/maximal_observation_extension.miz#L227-L230)
are unchanged. Only the bound and success of $D$ are added.

| Published source | Derivation and use in this proof |
| --- | --- |
| [#243 at 818c8cf, lines 3–160](https://github.com/aabaa/mizar-evo-base/blob/818c8cf40dac7a99c7178142163054daac54d734/foundation/src/maximal_single_observation_domains.miz#L3-L160) | Lines 3–155 and 227–230 retain total single-valued graphs, exact pair rows, the pair target, restricted success and inclusion maximality. |
| [#243, lines 165–1013](https://github.com/aabaa/mizar-evo-base/blob/818c8cf40dac7a99c7178142163054daac54d734/foundation/src/maximal_single_observation_domains.miz#L165-L1013) | Lines 235–1083. At 923 and 952, the restricted obstruction test and pair saturation imply that an equal-$F$ disagreement would survive removal of $G$. This yields consistency at 1934–1941, used at 1996. |
| [#243, lines 1014–1471](https://github.com/aabaa/mizar-evo-base/blob/818c8cf40dac7a99c7178142163054daac54d734/foundation/src/maximal_single_observation_domains.miz#L1014-L1471) | Lines 1090–1547. Classification gives the default's whole sides at 1919 and 2085. The reverse implication at 2354 proves maximality. Lines 2396 and 2419 force every extension to follow a retained witness. |
| [#255 at 2b909db, definitions and shared proof](https://github.com/aabaa/mizar-evo-base/blob/2b909dbc0b15f1b170ba9aa97dff9d77a30c7db4/foundation/src/common_maximal_observation.miz#L3-L1557) | Lines 3–196, 227–230 and 235–1571 include the shared #243 argument once. The trace rule at 1550–1570 is applied at 2323 and 2419. |
| [#255, lines 1688–1960](https://github.com/aabaa/mizar-evo-base/blob/2b909dbc0b15f1b170ba9aa97dff9d77a30c7db4/foundation/src/common_maximal_observation.miz#L1688-L1960) | Lines 1572–1844 prove that both defaults retain pure points and split every crossing, hence are maximal. Their bounds and maximality discharge the construction hypotheses at 2368 and 2377. Both extensions enter the necessity proof at 2571. |
| [#255, lines 1968–2025](https://github.com/aabaa/mizar-evo-base/blob/2b909dbc0b15f1b170ba9aa97dff9d77a30c7db4/foundation/src/common_maximal_observation.miz#L1968-L2025) | Lines 1851–1908 derive compulsory membership on pure fibers from blocking. Lines 2471–2495 apply it to both arbitrary maximal extensions. |

## Saved comparison

The sole locked offline comparison used Base
`966bd357269e7e20ad62211fa444f634ef034749`, processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` and verifier SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
Verifier and wrapper exited 0. The JSON result reported success and
stderr was empty. All seven hashes matched before and after.

```text
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
f61f888ced7b676bd6134b1397f0fc7c0860692936af2b57aa1c52c130716b2d  foundation/src/maximal_observation_extension.miz
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
```

Static review covered 473 justifications with a six-atom maximum. The
verifier emits no runtime atom trace. Supplementary enumeration over
input sizes 0–4 and both output sizes 0–3 tested 1,705,344 domains for
111,312 pair preimages. Among 1,446,216 successful starting domains,
1,270,464 had a unique maximal extension and 175,752 had several.
The enumeration determined maximality by strict inclusion.

Independent saved-evidence audit is pending. The comparison is closed.
No admission, pin or merge.
