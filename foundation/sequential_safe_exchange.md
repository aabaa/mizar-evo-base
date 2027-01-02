# N10M04 · When can two outputs be exchanged one at a time?

[SequentialSafeExchange](src/sequential_safe_exchange.miz#L242-L256)
tests the two orders using only opponents in the **original** domain.
Both orders reach the same maximal safe result. Either intermediate
can fail maximality, and both can fail in the same instance.

## Fixed data and edits

Use the data of [#269](https://github.com/aabaa/mizar-evo-base/blob/d38b0c1769877073f4895e1fc17b78934089d4bb/foundation/src/two_point_safe_exchange.miz#L180-L190)
and the single edit of [#256](https://github.com/aabaa/mizar-evo-base/blob/24d5c210597de3cc81fb0c44bda9b583dfec4849/foundation/src/safe_exchange_reverse.miz#L189-L199).
Take $R\subseteq A\times B$, $S\subseteq B\times C$ and $T\subseteq A\times C$.
The map $S$ is total and single-valued on $B$. For all objects $a,z$,
$aTz$ iff some $y\in B$ satisfies $aRy$ and $ySz$.
Any two $R$ rows indexed by $A$ agree on $B$ or are disjoint there.

A domain $W\subseteq C$ is safe when the $T$ rows restricted to $W$
satisfy that same law. Maximality is by inclusion within $C$.
Write $x\sim y$ when $x\ne y$ and $\{x,y\}$ is unsafe.
Let $N_W(x)=\{y\in W:x\sim y\}$.

Fix a maximal safe $D$, outsiders $p,q\in C\setminus D$, and distinct
$b,c$ with $N_D(p)=\{b\}$ and $N_D(q)=\{c\}$. This forces
$b,c\in D$ and $p\ne q$. The supplied final domain
$U=(D\setminus\{b,c\})\cup\{p,q\}$ is assumed safe and maximal.
Supply the two intermediates by membership as in #256.

| First move | Intermediate | Exact criterion for its maximality |
|---|---|---|
| Insert $p$ | $P=(D\setminus\{b\})\cup\{p\}$ | Every $x\in C\setminus(D\cup\{p\})$ with $N_D(x)=\{b\}$ conflicts with $p$. |
| Insert $q$ | $Q=(D\setminus\{c\})\cup\{q\}$ | Every $x\in C\setminus(D\cup\{q\})$ with $N_D(x)=\{c\}$ conflicts with $q$. |

**At least one order keeps every stage maximal iff at least one of the
two criteria holds.** Each order has one intermediate. Both are safe,
$q\notin P$, $p\notin Q$, $N_P(q)=\{c\}$ and $N_Q(p)=\{b\}$.
Thus each second exchange deletes exactly the current opponents and
produces $U$. The theorem is pointwise for supplied sets.

The [rival predicate](src/sequential_safe_exchange.miz#L165-L178)
describes a counterexample to a row of the table. Final maximality
forces every rival for the first move to conflict with the second
insertion. An outsider with both old opponents $b,c$ still has one
after either first move and cannot witness intermediate failure.

## A maximal final domain with neither intermediate maximal

Use six distinct outputs $b,c,p,q,x,y$. Take one singleton image row
for each output and one two-element image row for each pair below.

$$
\{b,p\},\quad \{c,q\},\quad \{b,x\},\quad \{q,x\},\quad
\{c,y\},\quad \{p,y\}.
$$

Let $A$ index those rows. Give each filled cell its own middle point
in $B$. Relate each row to its cells by $R$ and map each cell to its
column by $S$. This realizes exactly the indicated image $T$ with
disjoint source rows. Each listed pair conflicts by comparison with
a singleton row. On any unlisted pair all restricted rows have at most
one entry, so there are no further conflicts.

Both $D=\{b,c\}$ and $U=\{p,q\}$ are safe and block every outsider.
Yet $x$ can join $P=\{p,c\}$ and $y$ can join $Q=\{b,q\}$.
Their sole old opponents are respectively $b$ and $c$. The second
insertions $q$ and $p$ respectively block these two witnesses.

## Where the prior proofs enter

Both published Git archives matched their exact heads, saved modules
and comparison inputs. Only `.relations` and `.subset` are imported.
The proof derives the needed prior implications locally. The saved
`dependency.py` checks the blocks and their use sites.

| Prior proof | Local inference |
|---|---|
| #256 lines 3–164, 174–188, 200–733 and 938–944, shared data with #269 | [Lines 257–797](src/sequential_safe_exchange.miz#L257-L797) derive the ordered column tests from exact image and the source law. Bridge carries safety to a supplied edit. MaxTest converts maximality of a safe subset to blocking every outsider. OldPoints applies it to $D$. |
| #256 lines 737–936 and 1142–1266 | [One](src/sequential_safe_exchange.miz#L799-L1152) classifies unblocked outsiders and uses OldPoints at 1052 to turn containment in a singleton into equality. The same witness passes between opening and alternative in both directions. [FirstStep](src/sequential_safe_exchange.miz#L1260-L1280) applies One with the actual singleton. |
| #269 lines 712–774 and 779–788 | [Lines 1179–1258](src/sequential_safe_exchange.miz#L1179-L1258) recover the joint bound, distinctness and compatibility from both ordered column tests on $U$. [SecondStep](src/sequential_safe_exchange.miz#L1291-L1348) uses compatibility and AtB at 1313–1316 to preserve exactly the second opponent. Pointwise membership gives the same final edit at 1343. |
| #269 lines 1092–1120 and 1126–1152 | [Late](src/sequential_safe_exchange.miz#L1352-L1432) excludes $q$ as a rival using AtB. Final maximality supplies a conflict witness at 1372–1389. OnlyNew restricts it to $p$ or $q$. Rival compatibility excludes $p$ at 1430. |
| Both orders | [Lines 1435–1507](src/sequential_safe_exchange.miz#L1435-L1507) instantiate Route twice. Swapped checks the reversed deletion pair and insertions by membership. PTest and QTest give the disjunction. |

## Comparison record

The [owner review of #256](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8298331526)
was comparison-only. Its variable-capture caveat at `static.log:301`
concerns the expanded static diagnostic. The submitted proof has distinct
binders. The reported independent fresh-variable recount found 297
justifications with a maximum of six atoms. Prior audits lacked the
comparator executable and relied on saved provenance.

The sole new locked offline comparison passed on Base
`966bd357269e7e20ad62211fa444f634ef034749`. The available executable
matched SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
Its link to processor `b909a5faba5cb31877c17e0d6f6359db3972eb55` rests on
saved provenance. The new module SHA-256 is
`b31ee0478c3a38adb48b3280817d73f6fcedc992735b5d3b7f602dd2770f9033`.

Metadata, verification and runner exits were 0. Both command stderr
files were empty. Verification reported `success=true` and `error=null`.
All seven frozen inputs matched across four snapshots. The new static
check freshens binders and counts 358 justifications, at most six atoms
each, with seven explicit witnesses.

A supplementary check enumerated 33,856 row families on four to six
outputs and tested the row law on all strict supersets. Among 38,952
eligible exchanges, both orders worked in 26,592, only $p$ first in
5,820, only $q$ first in 5,820, and neither in 720.

The local archive `n10m04-sequential-safe-exchange.tar.gz` preserves
the raw logs and checks for independent review. No retry, formal
admission, pin change or merge.
