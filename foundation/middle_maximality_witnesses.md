# N11M09 · Witnesses to failure of both intermediate exchanges

[MiddleMaximalityWitnesses](src/middle_maximality_witnesses.miz#L266-L279)
characterizes simultaneous loss of maximality by **one ordered pair**
of old outsiders. Each witness can join its own intermediate safely.
Each is blocked by the other insertion in the final domain.

## Hypotheses

Use the supplied sets and membership definitions of
[#277](https://github.com/aabaa/mizar-evo-base/blob/2c8f091b652818c66d486cecff3e1de9e628408f/foundation/src/sequential_safe_exchange.miz#L242-L256)
and [#269](https://github.com/aabaa/mizar-evo-base/blob/d38b0c1769877073f4895e1fc17b78934089d4bb/foundation/src/two_point_safe_exchange.miz#L180-L190).
Take $R\subseteq A\times B$, $S\subseteq B\times C$ and
$T\subseteq A\times C$. The map $S$ is total and single-valued on $B$.
For all objects $a,z$, $aTz$ iff some $v\in B$ satisfies $aRv$ and $vSz$.
Any two $R$ rows indexed by $A$ agree on $B$ or are disjoint there.

A domain $W\subseteq C$ is safe if the $T$ rows restricted to $W$
obey the same row law. Maximality is by inclusion within $C$.
Write $s\sim t$ if $s\ne t$ and $\{s,t\}$ is unsafe, and put
$N_W(s)=\{t\in W:s\sim t\}$.

Fix a maximal safe $D$, points $p,q\in C\setminus D$ and $b\ne c$
with $N_D(p)=\{b\}$ and $N_D(q)=\{c\}$. In particular $b,c\in D$
and $p\ne q$. Assume the supplied final domain
$U=(D\setminus\{b,c\})\cup\{p,q\}$ is maximal safe.
The supplied intermediates are $P=(D\setminus\{b\})\cup\{p\}$
and $Q=(D\setminus\{c\})\cup\{q\}$. Both are safe by #277.

## The joint criterion

**Neither $P$ nor $Q$ is maximal iff there are distinct
$x,y\in C\setminus(D\cup\{p,q\})$ satisfying all entries below.**

| Witness | Original opponents | Compatible with | Conflicts with |
|---|---|---|---|
| $x$ | $N_D(x)=\{b\}$ | $p$ | $q$ |
| $y$ | $N_D(y)=\{c\}$ | $q$ | $p$ |

The [rival](src/middle_maximality_witnesses.miz#L165-L178) for a first
insertion is an old outsider different from that insertion with exactly
the indicated original opponent and compatible with that insertion.
The singleton condition excludes the other insertion as well. In
[paired](src/middle_maximality_witnesses.miz#L242-L264) the outer
existential fixes $x$ and the inner one chooses $y$ for that same $x$.
The second conclusion proves distinctness and the last column for
**every** choice of the two rivals.

Suppose both intermediates fail maximality. By #277 choose a rival
for each first move. At $b$, the first singleton test gives $x\sim b$
and the second gives $y\not\sim b$ since $b\ne c$. Thus $x\ne y$.
Both are outside $U$. Maximality of $U$ gives each a conflict there.
Neither has an opponent in $D\setminus\{b,c\}$, so #269 leaves only
$p$ or $q$. Compatibility with the first insertion forces $x\sim q$
and $y\sim p$. Conversely, project the pair onto its two rivals.
The only old opponent of each has been removed in its intermediate,
and the first insertion supplies no new opponent. Thus $x$ can join
$P$ and $y$ can join $Q$, proving both failures.

Compatibility in the third column matters. In the six-output example
of #277, the conflicts are $bp,cq,bx,qx,cy,py$ with $D=\{b,c\}$.
Adding the single conflict $px$ preserves both singleton tests,
both forced conflicts and final maximality, but now $P=\{p,c\}$
blocks every outsider. Both graphs are realized by a singleton row
for every output and a two-entry row per conflict, with a private
middle point for each occupied cell and $S$ mapping it to its column.

## Local proof dependencies

The published Git archives, local Git heads, saved modules and sole
prior comparison inputs matched. Only `.relations` and `.subset`
are imported. The following implications are derived within this module.
The archived `dependency.py` checks the shared blocks and use sites.

| Source | Use in the new proof |
|---|---|
| #277 lines 3–241, 243–251, 257–1152 | Identical definitions and hypotheses. [MaxTest through One](src/middle_maximality_witnesses.miz#L697-L1175) turns maximality into blocking on safe subsets. OldPoints at 1075 forces the old opponent set to be nonempty. Lines 1130–1172 carry the same outsider between an opening and a rival. |
| #269 lines 712–774, 779–788, 1092–1120 and 1126–1152 | [Joint membership and safety](src/middle_maximality_witnesses.miz#L1202-L1281) give the bound on $U$ and compatibility. [Late](src/middle_maximality_witnesses.miz#L1375-L1455) specializes the necessary coverage argument. Final maximality enters at 1400, Lost removes all old opponents and OnlyNew at 1424–1452 restricts the actual conflict to the insertions. Clear rules out the first at 1453. |
| #277 lines 1154–1506 | [Route and its two applications](src/middle_maximality_witnesses.miz#L1177-L1529) use One at 1288, verify the second edit and apply Late in both orientations. Swapped checks membership for the reversed exchange. PTest and QTest enter the joint equivalence at 1683. |
| New paired argument | [Separate and Forced](src/middle_maximality_witnesses.miz#L1531-L1588) compare the original tests at 1553–1556 and use the two instances of Late at 1574 and 1582. [Forward and Back](src/middle_maximality_witnesses.miz#L1590-L1685) use Forced at 1616, bind $y$ for the fixed $x$ at 1619 and 1628, then project those witnesses at 1653 and 1670. |

## Comparison record

The sole locked offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` returned `success=true`
and `error=null`. Metadata, verification and runner exits were all 0.
Both command stderr streams were empty. All seven input hashes agreed
across four snapshots. The static check freshened bound variables and
counted 396 justifications, at most six atoms each, with 11 explicit takes.

- Processor revision by saved provenance is `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
- Measured executable SHA-256 is `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
- Module SHA-256 is `8390cd20982f4e36577d4a172c0abf84eea1dd9ebd80b72b3e23d3433d064883`.

A supplementary enumeration varied the incidences of three additional
outsiders with zero or one old survivor. In 130,832 row families it
checked safety on strict supersets and compared all actual pairs of
safe additions to the criterion. Both intermediates failed in 1,536
families, with 1,632 ordered witness pairs and 96 families admitting
multiple pairs.

The [owner review of #256](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8298331526)
retains a variable-capture caveat about the expanded diagnostic at
`static.log:301`. Prior comparator audits relied on saved provenance.
The local archive `n11m09-middle-maximality-witnesses.tar.gz` preserves
the raw logs and exits for independent review. No replay, admission,
pin change or merge.
