# N12M07 · Adopting both intermediate witnesses

[JointMiddleWitnessAdoption](src/joint_middle_witness_adoption.miz#L281-L297)
proves that **the two witnesses can join the residual together exactly
when they do not conflict with each other**. Each blocks the other
witness's planned replacement. This holds for every choice of the pair.

## Setting

Use the supplied domains and relations of
[#293](https://github.com/aabaa/mizar-evo-base/blob/9bd68013b04019157bf837c0a98de722c15598c3/foundation/src/middle_maximality_witnesses.miz#L266-L279)
and [#269](https://github.com/aabaa/mizar-evo-base/blob/d38b0c1769877073f4895e1fc17b78934089d4bb/foundation/src/two_point_safe_exchange.miz#L180-L190).
Take $R\subseteq A\times B$, $S\subseteq B\times C$ and
$T\subseteq A\times C$. The map $S$ is total and single-valued on $B$.
For all objects $a,z$, $aTz$ iff some $v\in B$ satisfies $aRv$ and $vSz$.
Any two $R$ rows indexed by $A$ agree on $B$ or are disjoint there.

A subset $W$ of $C$ is safe when the $T$ rows restricted to $W$
obey this same row law. Maximality is by inclusion within $C$.
Write $s\sim t$ when $s\ne t$ and $\{s,t\}$ is unsafe, and let
$N_W(s)=\{t\in W:s\sim t\}$.

Let $D$ be maximal safe. Fix $p,q\in C\setminus D$ with
$N_D(p)=\{b\}$ and $N_D(q)=\{c\}$, where $b\ne c$.
Write $H=D\setminus\{b,c\}$. The planned result $U=H\cup\{p,q\}$
is maximal safe. Assume both intermediate domains
$P=H\cup\{c,p\}$ and $Q=H\cup\{b,q\}$ fail maximality.

## Which pairs work?

By #293 the two failures give a pair of distinct old outsiders
$x,y\in C\setminus(D\cup\{p,q\})$. The first two tests in each row
define the [rivals](src/joint_middle_witness_adoption.miz#L165-L178).
The last column follows from maximality of $U$.

| Witness | Old opponents | Compatible with | Conflicts with |
|---|---|---|---|
| $x$ for $P$ | $N_D(x)=\{b\}$ | $p$ | $q$ |
| $y$ for $Q$ | $N_D(y)=\{c\}$ | $q$ | $p$ |

For any such $x,y$, take the supplied $V=H\cup\{x,y\}$.
Then $V\subseteq C$ and

$$
V\text{ is safe}\quad\Longleftrightarrow\quad x\not\sim y.
$$

Indeed each singleton opponent has been deleted. Thus both $H\cup\{x\}$
and $H\cup\{y\}$ are safe. By the ordered column test of #269 the
only comparisons still needed are $(x,y)$ and $(y,x)$. Together these
are exactly the nonconflict test. Consequently some pair works iff
the two rival sets have a nonconflicting pair between them.

Even when $V$ is unsafe, the [exact opponent tests](src/joint_middle_witness_adoption.miz#L1914-L2016)
give $p,q\notin V$, $N_V(p)=\{y\}$ and $N_V(q)=\{x\}$.
Neither planned point conflicts with a survivor in $H$. Symmetry and
the table fix the two remaining incidences for each point. In particular
no safe extension of $V$ can contain either planned point.

### Why maximality does not transfer

Take $D=\{b,c\}$ on seven outputs $b,c,p,q,x,y,z$ with exactly the
conflicts $bp,cq,bx,cy,xq,yp,bz,pz$. Both $D$ and $U=\{p,q\}$ are
maximal safe. The witnesses $x,y$ extend $P,Q$ respectively. The safe
$V=\{x,y\}$ still admits $z$. Add the single conflict $xy$ and neither
intermediate gains maximality, yet the same pair now fails the joint test.
Here $z$ cannot replace $x$ as a rival because it conflicts with $p$.

Both examples arise from a singleton image row for each output and a
two-entry row per listed conflict. Give each occupied cell a private
middle point and let $S$ send it to the cell's column. The source rows
are disjoint. A conflict retained in full violates the image row law
against a singleton row, while avoiding all conflicts leaves only
empty and singleton restrictions.

## Local proof dependencies

Only `.relations` and `.subset` are imported. Both published modules
matched the corresponding Git heads, publication archives and prior
comparison inputs byte for byte. The proof derives the needed implications
locally. The saved `dependency.py` checks the source blocks and citations.

| Established source | Inference in this module |
|---|---|
| #293 lines 3–265, 267–275, 280–1529 | [MaxTest through QTest](src/joint_middle_witness_adoption.miz#L715-L1547) use blocking on $D$ at 1093 and on $U$ at 1418. Late at 1471 eliminates all survivors and the compatible first insertion. Route at 1491 and 1508 gives both orientations. |
| #293 lines 1531–1634 | [Separate through Witnesses](src/joint_middle_witness_adoption.miz#L1549-L1657) distinguish the rivals at $b$, force both cross-conflicts at 1592 and 1600, then choose $y$ for the fixed $x$ at 1637 and 1646. Line 1657 consumes both failures. Lines 1697–1721 recover distinctness and the two singleton tests for arbitrary rivals. |
| #269 lines 681–704, 712–745, 776–874 | [Single](src/joint_middle_witness_adoption.miz#L1660-L1683) and [Safety](src/joint_middle_witness_adoption.miz#L1730-L1864) apply with $(x,y,V)$ in place of $(p,q,U)$. Read supplies necessity at 1777. The singleton tests enter at 1793 and 1805. Distinctness rules out coincident endpoints at 1852–1855, and Complete gives sufficiency at 1860–1861. |
| #269 lines 157–170, 878–928 | [Reverse and both applications](src/joint_middle_witness_adoption.miz#L1866-L2016) adapt the singleton argument to planned points outside $D$. Exclude at 1894 and Single at 1944 and 1995 replace the old requirement that the displaced point belong to $D$. The forced conflicts enter at 1919 and 1970. Reverse at 1959 and 2010 yields both exact opponent sets. |

## Comparison record

The sole locked offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` returned `success=true`
and `error=null`. Metadata, verification and runner exits were all 0.
Both stderr streams were empty. All seven input hashes agreed across
four snapshots. The static check freshened bound variables and counted
504 justifications with at most six atoms each and nine explicit takes.

- Processor revision by saved provenance is `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
- Measured executable SHA-256 is `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
- Module SHA-256 is `1e52d6952bdbd7b76c8280fa09e08f3226ef84800474c2443296953303394650`.

Supplementary enumeration varied two further outsiders, all mutual
conflicts among the four outsiders and zero or one survivor. Direct
row checks on 45,184 families found 54,144 ordered witness pairs.
Of these, 27,072 gave unsafe domains, 20,924 gave maximal safe domains
and 6,148 gave extendible safe domains. In 4,256 families the choice
of witnesses changed the safety outcome.

The local archive `n12m07-joint-middle-witness-adoption.tar.gz` preserves
the comparison for independent review. The [owner's #256 caveat](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8298331526)
about variable capture in the earlier `static.log:301` diagnostic remains
in force. No replay, admission, pin change or merge.
