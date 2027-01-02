# When can one observation be dropped?

[ObservationRemovalObstructions](src/observation_removal_obstructions.miz#L105-L115)
is an original Base result for [N5M10](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8293268265).
Let $F:A\to B$ and $G:A\to C$ be total functions. Supply the total pair
map $H:A\to B\times C$ with $H(x)=(F(x),G(x))$ and a set $U\subseteq A$
such that $U=H^{-1}[W]$ for some $W\subseteq B\times C$. Write $R_F$ for
the existence of a target $V\subseteq B$ with $U=F^{-1}[V]$, and define
$R_G$ using $C$ and $G$.

$$
\begin{aligned}
\neg R_F &\iff \exists u\in U,\ x\in A\setminus U\quad
 F(u)=F(x)\ \land\ G(u)\ne G(x),\\
\neg R_G &\iff \exists v\in U,\ y\in A\setminus U\quad
 G(v)=G(y)\ \land\ F(v)\ne F(y).
\end{aligned}
$$

If both fail, **every** choice of the two witnesses satisfies
$\{u,x\}\ne\{v,y\}$. The pairs may share a point. For example, take
$A=\{a,b,c\}$, $U=\{a\}$ and pair outputs $(0,0),(0,1),(1,0)$ in that
order. The first witness is $(a,b)$ and the second is $(a,c)$.

## Proof

[Representability](src/observation_removal_obstructions.miz#L120-L320)
is equivalent to saturation under sharing a value. In a preimage, a
member's unique output belongs to the target, so every input sharing
it belongs to the preimage. Conversely, use the bounded image of $U$
as target. Totality gives the forward inclusion. In the reverse
direction, each selected output comes from a member of $U$, and
saturation includes the input sharing that output.

Apply this to $H$. If two inputs share both component values $b,c$,
the [row law](src/observation_removal_obstructions.miz#L489-L581) gives
both edges to $(b,c)$ in $H$. Consequently if one input is in $U$,
so is the other. This is where the hypothesis on $U$ matters. With
two constant maps on a two-point domain and $U$ a singleton, neither
component represents $U$ and neither can distinguish the two points.
The pair map cannot represent that singleton either.

[Keep one component](src/observation_removal_obstructions.miz#L328-L487).
If its saturation fails, a member and an exterior point share an
output. The graph bound places that output in the codomain. By the row
argument the other component must distinguish the points, giving the
required witness. The proof takes the contrapositive and constructs the
witness explicitly. Conversely a witness directly contradicts saturation.
[KeepF and KeepG](src/observation_removal_obstructions.miz#L582-L627)
apply this argument separately. For the second application only the order
of the two equalities changes. The original $H$ still takes values in
$B\times C$.

[Distinct](src/observation_removal_obstructions.miz#L629-L714) proves
the universal claim about witnesses. Equality of the unordered pairs
would identify the two members of $U$ and the two exterior points.
The first witness's equality of $F$-values would contradict the second
witness's inequality. This proof does not require four distinct inputs.

No injectivity, surjectivity, cardinality or nonemptiness is required.
For $U=\varnothing$ or $U=A$ both maps represent $U$ and no crossing
exists, including when $A$ is empty.

## Exact sources and use

The isolated comparison has room for one new article alongside the
six common files. It rederives the needed clauses locally, importing
only [relations](src/relations.miz) and [subset](src/subset.miz).

| Published proof | Local lines | Use |
| --- | --- | --- |
| [#138 PairMapKernelIntersection, cfef7fd, 5–24, 50–56, 71–76](https://github.com/aabaa/mizar-evo-base/blob/cfef7fd5d385d102520f6b4af79939883892174f/foundation/src/pair_map.miz#L5-L76) | [6–40](src/observation_removal_obstructions.miz#L6-L40) | Same bounded graph, totality, uniqueness, pair rows and common output. For total maps, absence of a common output is exactly inequality of the two values. |
| [#138, 128–132, 137–141, 148–151, 164–181](https://github.com/aabaa/mizar-evo-base/blob/cfef7fd5d385d102520f6b4af79939883892174f/foundation/src/pair_map.miz#L128-L181) | [105–109](src/observation_removal_obstructions.miz#L105-L109), [322–365](src/observation_removal_obstructions.miz#L322-L365) | Use the supplied graph with the parent's product bound and exact rows. These determine the entire graph since every output is a pair. Recover the endpoint law from the component bound. |
| [#138, 1004–1064](https://github.com/aabaa/mizar-evo-base/blob/cfef7fd5d385d102520f6b4af79939883892174f/foundation/src/pair_map.miz#L1004-L1064) | [516–581](src/observation_removal_obstructions.miz#L516-L581) | Assemble both rows from the two common values as at 1016–1053. Apply saturation to the rows. The injectivity implication in #138 is unused. |
| [#133 KernelSaturatedPreimage, 72f59f7, 5–36, 44–58](https://github.com/aabaa/mizar-evo-base/blob/72f59f76d82153bf19d53716c190f988aaf3b056/foundation/src/kernel_saturated_preimage.miz#L5-L58) | [43–81](src/observation_removal_obstructions.miz#L43-L81), [120–143](src/observation_removal_obstructions.miz#L120-L143) | Same total function, saturation, bounded images and existential target with its singleton guard. Unfold #138's graph predicates to obtain #133's hypotheses, retaining $U\subseteq A$. |
| [#133, 62–75, 87–148](https://github.com/aabaa/mizar-evo-base/blob/72f59f76d82153bf19d53716c190f988aaf3b056/foundation/src/kernel_saturated_preimage.miz#L62-L148) | [130–219](src/observation_removal_obstructions.miz#L130-L219) | Recover totality, uniqueness and the image bound. Use the selected output and inclusion arguments for each representing target. |
| [#133, 236–335, 341–383](https://github.com/aabaa/mizar-evo-base/blob/72f59f76d82153bf19d53716c190f988aaf3b056/foundation/src/kernel_saturated_preimage.miz#L236-L383) | [221–320](src/observation_removal_obstructions.miz#L221-L320), [335–339](src/observation_removal_obstructions.miz#L335-L339), [499–512](src/observation_removal_obstructions.miz#L499-L512) | Specialize the membership proof to the canonical target, use extensionality and take that target. Apply the equivalence to the retained map and the supplied pair map. |

## Saved comparison

One isolated `mizar verify --locked --offline --message-format json`
comparison passed with exit 0, JSON success and empty stderr. Base
`966bd357269e7e20ad62211fa444f634ef034749` and processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` were fixed.
The verifier SHA-256 remained
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
All seven SHA-256 digests matched before and after.

```text
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
5ac50d2164e306d87bb701b105b40d939ad89ffa3e5a134d879aa6b522232ce5  foundation/src/observation_removal_obstructions.miz
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
```

Static review covered all 117 justifications within the six-atom limit.
The processor emits no runtime atom trace. A separate finite check enumerated
87,324 pairs of total maps on domains of sizes 0 through 5 with each
codomain of size 0 through 3. Selecting subsets of attained pair values
gave 1,409,784 eligible cases. Both components failed separately in
589,680 cases, with 1,728,480 choices of opposing witnesses. Every choice
gave distinct unordered pairs. These counts are supplementary checks.

This is a local comparison pending independent saved-evidence review.
Formal admission and existing holds remain unchanged.
