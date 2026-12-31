# B87 · Residuation along a composite

[Original Base draft](src/residual_composition.miz) for parent
`966bd357269e7e20ad62211fa444f634ef034749`. The only imports are
`.relations` and `.subset`. The source uses no B85 or B86 declarations.

For arbitrary relations $R\subseteq A\times B$,
$S\subseteq B\times C$ and $T\subseteq A\times D$,
`ResidualComposition` proves the set equality
$$
  Q(R;S,T)=Q(S,Q(R,T))\quad\text{in }\mathcal P(C\times D).
$$

Here $a(R;S)c$ means that some $b\in B$ satisfies $aRb$ and
$bSc$. For relations $F,G$ with common source and respective
target bounds $X,Y$, the public function `right_residual(X,Y,F,G)`
constructs
$$
  Q(F,G)=\{(x,y)\in X\times Y\mid
           \forall z\;(zFx\Rightarrow zGy)\}.
$$
The bounds are part of the definition. Replacing $X$ by the range
of $F$ would drop every empty column, even though such a column
allows every $y\in Y$.

## Supplied relations

`SuppliedResidualComposition` assumes the product bounds and pair
characterizations for four supplied sets.

| Set | Meaning | Bound |
| --- | --- | --- |
| $P$ | $R;S$ | $A\times C$ |
| $U$ | $Q(R,T)$ | $B\times D$ |
| $L$ | $Q(P,T)$ | $C\times D$ |
| $V$ | $Q(S,U)$ | $C\times D$ |

* **From L to V.** Fix $(c,d)\in L$. For any $bSc$, the bound on
  $S$ gives $b\in B$. For each $aRb$, use that same $b$ as
  witness for $aPc$. The universal test for $L$ gives $aTd$.
  Thus $bUd$ for every $bSc$, as required for $cVd$.
* **From V to L.** Fix $(c,d)\in V$ and any $aPc$. Open its
  witness $b\in B$. First apply the universal test for $V$ to
  $bSc$ to obtain $bUd$. Then apply the test for $U$ to
  $aRb$ to obtain $aTd$. This proves $cLd$.

Each member of either graph has coordinates in $C\times D$, so the
two implications give full membership equivalence and extensional
equality. No totality, functionality, nonemptiness or choice is needed.

## Construction and comparison

`ResidualComposition` assumes only the three input bounds. It constructs
the composite by separation on $A\times C$ and proves that every
two-edge path has endpoints there. It proves the residual cut's bound
and pair characterization once, then specializes them to the three
residuals and applies the supplied theorem.

The local screen covered 322 previous comparisons in 79 series, including
stopped attempts. No equivalent obligation was found. The earlier
`UniversalCompositePreimage` acts on a subset along a supplied composite.
B85 treats greatestness and B86 treats variance and preservation laws.

The sole comparison `001` used the fixed processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` with the six-atom limit,
locked and offline. Verification exited 0 with `success=true`, no error
and empty stderr. The evidence preserves all seven inputs and raw
streams. Independent finite checks covered 172,347 relation triples
and 744,997 output pairs across 85 carrier size combinations.

| Saved item | SHA-256 |
| --- | --- |
| Source | `c54f8592141a4aa7f083c90a0e81b226f8069f0ccdb9c840c480f88daaa2b78d` |
| Both statements | `0f600e34cee69dd1ffe6ceac50d69103db63488a9da440f8707d5f33eb82bd19` |
| Fixed executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

Local comparison only. Independent review and admission remain pending.
No replay, Gate execution, Kernel change or pin change.
