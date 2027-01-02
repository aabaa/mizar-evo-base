# N8M02 · Reversing a safe output exchange

[SafeExchangeReverse](src/safe_exchange_reverse.miz#L189-L199) ·
[Owner request, item 2](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8297347272)

**Deleting just $p$ is the least way to put any removed $b$ back.**
This recovers $D$ exactly when $b$ was the only point removed.
Even then, the exchanged domain can fail to be maximal.

## Setting and result

Keep the fixed data of [Base #242](https://github.com/aabaa/mizar-evo-base/blob/75e556d3d878b8a6c96798b0e5341823e8afc1d0/foundation/src/safe_domain_exchange_maximality.miz#L164-L173)
and [Base #236](https://github.com/aabaa/mizar-evo-base/blob/edd82074d3f5e502ad135e3a84b88e94d084e7e9/foundation/src/maximal_safe_output_domain.miz#L141-L154).
The source keeps $B$ for the middle set, uses $K$ for the requested
conflict set and writes $U$ for $D'$.

We have $R\subseteq A\times B$, $S\subseteq B\times C$ and
$T\subseteq A\times C$. The map $S$ is total and single-valued on $B$.
For all objects $x,c$, $xTc$ iff some $y\in B$ satisfies $xRy$ and $ySc$.
Any two $R$ rows indexed by $A$ agree on $B$ or are disjoint there.
Write $L(W)$ for that law on the $T$ rows restricted to outputs in $W$.
Two distinct outputs conflict, written $x\sim y$, when $L(\{x,y\})$
fails. Write $N_W(x)$ for the members of $W$ conflicting with $x$.

Supply an inclusion-maximal safe $D\subseteq C$, an outsider
$p\in C\setminus D$, and sets $K=N_D(p)$ and
$U=(D\setminus K)\cup\{p\}$. Then $U\subseteq C$ is safe.
For each $b\in K$ the theorem gives the following conclusions.

1. $b\notin U$ and $N_U(b)=\{p\}$. Deleting $\{p\}\subseteq U$ and adding
   $b$ succeeds. Every $H\subseteq U$ with $L((U\setminus H)\cup\{b\})$
   contains $\{p\}$.
2. $(U\setminus\{p\})\cup\{b\}=D$ iff $K=\{b\}$.
3. If $K=\{b\}$, then $U$ is inclusion-maximal iff there is **no**
   $q\in C\setminus D$ with $q\ne p$, $q\not\sim p$ and $N_D(q)=\{b\}$.

The [definitions](src/safe_exchange_reverse.miz#L157-L187) express equality
by membership. In particular, `edited(b,U,unordered_pair(p,p),D)` tests
the reverse edit directly against $D$. The obstruction tests every old
partner of $q$ using `all_mates`. No extra set of partners needs to exist.

## Proof and parent uses

Only `.relations` and `.subset` are imported. The new proof derives the
needed implications locally. Parent lines below refer to the exact sources
linked above. The saved dependency map checks the shared text and substitutions.

| Parent conditions and lines | Use in the new proof |
|---|---|
| #236 3–140, 142, 155–510 and #242 3–156, 165–169, 174–528 | [Lines 200–554](src/safe_exchange_reverse.miz#L200-L554) use the exact image at 206 and 256 and the source law at 338 and 384. Pair at 479 tests both column orders. Bridge at 516 and 528 connects pointwise safety with the row law for any supplied edit. Exclude at 552–553 rules out retaining a conflict. |
| #242 530–763, using #236 537–683 | [Lines 556–788](src/safe_exchange_reverse.miz#L556-L788) derive Enough for any safe starting domain and MaxTest for a safe subset of $C$. The marked extensions of #236 126–139 test inclusion-maximality. Exact membership at 739–747 and old safety at 784 give the safe edit, then Bridge at 786–787 gives $L(U)$. |
| #242 790–944 | [Lines 790–944](src/safe_exchange_reverse.miz#L790-L944) classify unblocked outsiders of $U$ at 820, 838 and 878. Lines 887–935 apply MaxTest to the safe $U$ and prove nonmaximality iff some other old outsider compatible with $p$ has $N_D(q)\subseteq K$. Lines 940–944 apply original maximality to $D$. |
| #242 695–728, #236 246–277, 366–435 | [Lines 952–999](src/safe_exchange_reverse.miz#L952-L999) reverse the conflict at 961 and exclude $b$ from $U$ at 970. Every survivor coexisted with $b$ in $D$, so Read in both orders and Pair at 985–990 exclude any other conflict. Lines 995–998 retain the actual conflict with $p$. |
| #236 525–536, 537–592, 757–813 | [Lines 1001–1084](src/safe_exchange_reverse.miz#L1001-L1084) specialize Repair and Least to $U,b$. Exclude at 1013 gives necessity. Enough and the proved safety of $U$ at 1019–1020 give sufficiency. Repair supplies success at 1052 and the lower bound at 1060–1074. Lines 1082–1083 apply Least to the exact singleton. |
| Reverse membership | [Lines 1086–1134](src/safe_exchange_reverse.miz#L1086-L1134) use $p\notin D$ at 1094–1095 to reduce the result to $(D\setminus K)\cup\{b\}$. Every removed point must equal $b$ for recovery at 1112–1115. Conversely $b\in D$ and the singleton test give recovery at 1124–1131. |
| #242 883–944, 956–988 | [Lines 1136–1269](src/safe_exchange_reverse.miz#L1136-L1269) specialize containment at 1163. OldPoints at 1168 supplies a witness at 1172. Lines 1179–1197 identify it with $b$ and prove exactness. Lines 1212–1219 recover containment. Both directions keep the same $q$ at 1237 and 1258. Line 1265 uses Criterion. |

For example, take image rows $\{b,p,q\}$ and $\{b\}$ on these three
outputs. They arise from disjoint source rows by using a separate middle
point for every entry and mapping it to its column. Then $D=\{b\}$ is
maximal and exchanging in $p$ is reversible, but $q$ can join $U=\{p\}$.
Its sole old conflict was $b$.

## Saved comparison

The sole locked offline comparison passed. Metadata and verification each
exited 0 with empty stderr. Verification reported `success=true`. All seven
files matched across four snapshots. The static check counted 297
justifications with at most six atoms each and seven explicit witnesses.

A separate finite check evaluated all 65,536 families of rows on four
outputs, grouped by their 64 distinct safety tables. It checked 432
reverse edits and 1,272 choices of deletion against the row law. Of the
252 singleton exchanges, 156 preserved maximality and 96 lost it.
The other 180 reverse edits returned strict subsets of $D$.

- Base `966bd357269e7e20ad62211fa444f634ef034749`
- Fixed processor `b909a5faba5cb31877c17e0d6f6359db3972eb55` by saved provenance and binary digest
- Source SHA-256 `128d8e413556b58fcbd408c5d55251a5c58bfa6028fe3b1e665e768b268cbe08`

The local archive `n8m02-safe-exchange-reverse.tar.gz` preserves the proof,
patch, parent checks and raw logs for independent saved-file review.
Review remains pending. No retry, admission, pin change or merge.
