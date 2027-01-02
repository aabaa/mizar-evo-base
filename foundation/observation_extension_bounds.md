# Forced and possible points in maximal observation extensions

[ObservationExtensionBounds](src/observation_extension_bounds.miz#L249-L266)
is an original Base result for N10M03, 2 January 2027.

Keep the hypotheses of [#268](https://github.com/aabaa/mizar-evo-base/blob/31325d62dac22b81e473b192276f83bf0849370d/foundation/src/maximal_observation_extension.miz#L226-L234).
The maps $F:A\to B$, $G:A\to C$ and $H=(F,G)$ are total, and
$U\subseteq A$ is the preimage of a subset of $B\times C$ under $H$.
A domain $S\subseteq A$ succeeds when $U\cap S=S\cap F^{-1}[V]$ for some
$V\subseteq B$. Fix a successful $D$. Let $\mathcal M_D$ consist of the
inclusion-maximal successful domains containing $D$. Each domain may
use its own target $V$.

Write $P$ and $Q$ for the inside-first and outside-first extensions
of #268. **Two extensions suffice to determine every forced point
and every possible point.** The [bounded definitions](src/observation_extension_bounds.miz#L220-L247)
compute the core $L$ and union $R$ directly from $D$. The theorem gives

$$
 L=\bigcap_{E\in\mathcal M_D}E=P\cap Q,\qquad
 R=\bigcup_{E\in\mathcal M_D}E=P\cup Q,\qquad
 |\mathcal M_D|=1 \iff L=R.
$$

For a nonempty $F$-fibre $K$, let $I=K\cap U$ and $O=K\setminus U$.
A pure fibre has one empty side. Success prevents $D$ from meeting
both sides of a mixed fibre.

| Fibre | $P\cap K$ | $Q\cap K$ | Forced $L\cap K$ | Possible $R\cap K$ |
| --- | --- | --- | --- | --- |
| Pure, touched or missed | $K$ | $K$ | $K$ | $K$ |
| Mixed, $D$ meets $I$ | $I$ | $I$ | $I$ | $I$ |
| Mixed, $D$ meets $O$ | $O$ | $O$ | $O$ | $O$ |
| Mixed, $D$ misses $K$ | $I$ | $O$ | $\varnothing$ | $K$ |

Possibility is pointwise. For example, take fibres $\{a,b,c\}$,
$\{d,e\}$ and $\{f\}$, with $U=\{a,d\}$, $D=\{b\}$ and $G$ injective.
Both extensions contain $b,c,f$ and exclude $a$. One adds $d$, the
other $e$. The union fails the $F$-only test on $d,e$ and the core
can still be enlarged. If $D$ also contains $e$, the two bounds both
become $\{b,c,e,f\}$.

## Proof and dependency on #268

The comparison includes one candidate article. It derives the needed
facts locally from the published definitions. The #268 Git source,
published file and saved proof input agreed byte for byte. Lines 3–219,
227–233 and 235–2423 there match lines 3–219, 250–256 and 267–2455 here.

1. [Success on D](src/observation_extension_bounds.miz#L1956-L2045)
   gives agreement on every shared output, using the restricted test and
   pair saturation at lines 955 and 984. The completion follows any
   witness in $D$ on a touched fibre. The [construction](src/observation_extension_bounds.miz#L2103-L2410)
   proves $P,Q\in\mathcal M_D$ by applying this rule to both maximal
   defaults. This also ensures existence for empty $D$ or empty $A$.
2. [Bounds](src/observation_extension_bounds.miz#L2456-L2562) applies
   pure-point necessity at line 2478. On a touched fibre it applies
   #268's `Fixed` and `Touched` to the same witness at lines 2510 and
   2519. Thus every extension keeps precisely the points with no
   opposite-side witness in $D$ there. Every such conflict implies
   contact, so $L\subseteq E\subseteq R$ for every $E\in\mathcal M_D$.
3. [Sharp](src/observation_extension_bounds.miz#L2564-L2627) unfolds both
   priority tests to prove $P\cap Q\subseteq L$ and $R\subseteq P\cup Q$.
   [Points](src/observation_extension_bounds.miz#L2629-L2757) specializes
   universal membership to both actual extensions at lines 2704–2711.
   It supplies each as an existential witness at lines 2721 and 2731.
   These directions close both chains of inclusions.
4. [Uniqueness](src/observation_extension_bounds.miz#L2759-L2915)
   follows by extensionality when the bounds agree. Conversely,
   uniqueness forces $P=Q$ at line 2853, so sharpness gives
   $R\subseteq L$. The inclusion $L\subseteq P\subseteq R$ gives
   the reverse. Both bounds lie in $A$. This recovers uniqueness
   directly, without assuming #268's contact criterion.

## Saved comparison

The sole locked offline comparison used Base
`966bd357269e7e20ad62211fa444f634ef034749`, processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` and verifier SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
Verifier and wrapper exited 0. JSON reported success and both stderr
files were empty. All seven input hashes matched before and after.

```text
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
5e3e2c60efae85b376127e6e1d26ac63571458d5e352e2b376315e48903d1144  foundation/src/observation_extension_bounds.miz
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
```

Static review covered 515 justifications with a six-atom maximum.
The verifier emits no runtime atom trace. Supplementary enumeration
used input sizes 0–4 and both output sizes 0–3. It selected maximal
domains by strict inclusion and scanned all extensions of each of
1,446,216 successful starting domains. The two bounds coincided
in exactly the 1,270,464 unique cases and differed in the other 175,752.

The comparison is closed. Independent saved-evidence audit is pending.
No replay, admission, pin or merge.
