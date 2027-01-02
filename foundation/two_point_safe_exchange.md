# N9M06 · Two-point exchange in a maximal safe domain

[TwoPointSafeExchange](src/two_point_safe_exchange.miz#L180-L190) gives
[the two criteria](src/two_point_safe_exchange.miz#L135-L178) for replacing
two outputs at once. Neither single exchange has to preserve maximality.

## Statement

Keep the original data of [#242](https://github.com/aabaa/mizar-evo-base/blob/75e556d3d878b8a6c96798b0e5341823e8afc1d0/foundation/src/safe_domain_exchange_maximality.miz#L164-L173)
and [#256](https://github.com/aabaa/mizar-evo-base/blob/24d5c210597de3cc81fb0c44bda9b583dfec4849/foundation/src/safe_exchange_reverse.miz#L189-L199).
We have $R\subseteq A\times B$, $S\subseteq B\times C$ and
$T\subseteq A\times C$. The map $S$ is total and single-valued on $B$.
For all objects $x,z$ we have
$xTz\iff\exists y\in B\ (xRy\land ySz)$.
Any two $R$ rows indexed by $A$ agree on $B$ or are disjoint there.

Write $L(W)$ for the same row law on $T$ restricted to outputs in $W$.
Distinct outputs $x,y$ conflict, written $x\sim y$, if $L(\{x,y\})$ fails.
Let $N_W(x)$ denote the opponents of $x$ in $W$.
Take an inclusion-maximal safe $D\subseteq C$ and $p,q\in C\setminus D$
with $N_D(p)=\{b\}$ and $N_D(q)=\{c\}$, where $b\ne c$.
The exact singleton tests imply $b,c\in D$ and $p\ne q$.

For any supplied $U=(D\setminus\{b,c\})\cup\{p,q\}$, we have $U\subseteq C$ and

1. **Safety** holds exactly when $p\not\sim q$.
2. **Given safety**, $U$ is inclusion-maximal exactly when every
   $x\in C\setminus(D\cup\{p,q\})$ with $N_D(x)\subseteq\{b,c\}$
   satisfies $x\sim p$ or $x\sim q$.

The removed points have their own witnesses. Both lie outside $U$,
with $N_U(b)=\{p\}$ and $N_U(c)=\{q\}$. Every old outsider passing
the containment test had at least one opponent in the deleted pair.

## Why both old opponents matter

Take five outputs $b,c,p,q,x$ with just the conflicts $bp,cq,bx,cx$.
Realize these by a singleton image row for each output and a two-element
row for each listed pair. Give every row entry its own middle point,
mapped by $S$ to its column, so the source rows are disjoint.
Then $D=\{b,c\}$ is maximal. Either single exchange leaves an opponent
of $x$ in place. The joint result $\{p,q\}$ is safe but $x$ can now join it.
Checking only outsiders with a single old opponent would miss $x$.

## Proof dependencies

The published heads linked above matched the archived proofs and their
saved comparison inputs byte for byte. Only `.relations` and `.subset`
are imported. The following steps are local derivations from those sources.

| Prior source | Inference in this proof |
|---|---|
| #242 lines 3–95, 103–140, 174–455 and 510–707, shared with #256 | [Lines 191–670](src/two_point_safe_exchange.miz#L191-L670) use exact image witnesses and the source law to obtain Read, Complete and Pair. Enough permits deleting any superset of the opponents. MaxTest equates maximality with blocking every outsider of a safe subset of $C$. The marked extension test includes both single additions and arbitrary safe supersets. |
| #242 lines 530–588 and 744–763 | [Single and Safety](src/two_point_safe_exchange.miz#L681-L874) apply Enough twice with the same deletion $\{b,c\}$. These pointwise tests cover every ordered pair except the two cross orders, which Pair handles. Conversely Read on $U$ supplies both orders. |
| #256 lines 952–999 | [Reverse, RemovedB and RemovedC](src/two_point_safe_exchange.miz#L876-L981) reuse the two Read applications and Pair from OnlyP to exclude every survivor. Distinct singleton opponents rule out the other insertion. [BlockRemoved](src/two_point_safe_exchange.miz#L1031-L1056) uses each reverse singleton separately at lines 1171 and 1173. No restoration claim for a two-element deletion is needed. |
| #256 lines 938–944 and #242 lines 956–988 | [OldPoints](src/two_point_safe_exchange.miz#L671-L677) applies MaxTest to $D$. [Nonempty](src/two_point_safe_exchange.miz#L985-L1017) carries the actual old witness into $\{b,c\}$. |
| #242 lines 790–936 | [Classify and Criterion](src/two_point_safe_exchange.miz#L1058-L1203) extend the surviving-opponent argument to both insertions. A partner in $U$ is either an old survivor, $p$ or $q$. Lines 1148 and 1186 use this test in opposite directions. Line 1197 applies MaxTest to the safe result. |

## Comparison evidence

The [owner review](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8298331526)
was comparison-only. Its #256 variable-capture caveat concerns the
expanded diagnostic at `static.log:301`. The submitted proof and the
reported independent fresh-variable recount are separate evidence.
The prior audits lacked the comparator binary and relied on saved
provenance. This work makes no new approval claim.

The sole new locked offline comparison used Base
`966bd357269e7e20ad62211fa444f634ef034749` and processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` by saved provenance.
The available executable matched the recorded SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
The module SHA-256 was
`e3c19da4d0a6cb06e40ac9cc92c8c6896fa4f790d41d0c7bf89273a4b88449dd`.

Metadata, verification and the runner each exited 0. Both command stderr
files were empty. Verification reported `success=true` and `error=null`.
All seven frozen inputs agreed across four snapshots. The static check
used fresh binders and counted 292 justifications, at most six atoms
each, with five explicit witnesses.

A supplementary check evaluated the row law and all strict supersets
for 125,784 exchanges across 33,856 row families on four to six outputs.
Of these, 62,892 were unsafe, 38,952 safe and maximal, and 23,940 safe
and nonmaximal. The local archive `n9m06-two-point-safe-exchange.tar.gz`
preserves the raw comparison and checks for independent review.
No retry, formal admission, pin change or merge.
