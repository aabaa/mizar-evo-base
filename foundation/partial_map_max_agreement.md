# B49 · Largest agreement region of two partial maps

[PartialMapMaxAgreement](src/partial_map_max_agreement.miz#L92-L123)
is an original Base draft for [Formal #39, B49](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8238908194).
Its first and only isolated comparison passed. Independent review is pending.

Let $R,S\subseteq A\times B$ be single-valued graphs. Each row may be
empty. Separate three subsets of $A$ by the following tests.

$$
\begin{aligned}
N &= A\setminus(\operatorname{dom}R\cup\operatorname{dom}S),\\
V &= \{x\in A\mid \exists y\ ((x,y)\in R\land (x,y)\in S)\},\\
E(R,S) &= N\cup V.
\end{aligned}
$$

Every key in $E(R,S)$ is defined on both sides or on neither side.
For every $U\subseteq A$ the theorem gives

$$
R\cap(U\times B)=S\cap(U\times B)
\quad\Longleftrightarrow\quad U\subseteq E(R,S).
$$

Taking $U=E(R,S)$ gives agreement on the region itself. The forward
implication makes it the largest such region. For every third partial
map $T$ on the same carriers the theorem also constructs $E(S,T)$ and
$E(R,T)$ and proves

$$
E(R,S)\cap E(S,T)\subseteq E(R,T).
$$

## What happens at an empty row

For $A=\{0,1,2,3,4\}$ and $B=\{0,1\}$, consider the following graphs.

| Key | R | S | In the region |
| --- | --- | --- | --- |
| 0 | undefined | undefined | Yes, in N |
| 1 | 0 | 0 | Yes, in V |
| 2 | 0 | undefined | No |
| 3 | undefined | 1 | No |
| 4 | 0 | 1 | No |

Both restrictions to $\{0,1\}$ consist of the single pair $(1,0)$.
The common graph has domain $\{1\}$. In [B37, Base #115](https://github.com/aabaa/mizar-evo-base/pull/115)
the inputs are total, so $N$ is empty and the common graph's domain
already gives the whole equalizer. For two empty graphs, $E(R,S)=A$
even when $B$ is empty.

## Proof guide

1. [Classify the rows](src/partial_map_max_agreement.miz#L151-L374).
   An edge in either graph witnesses occupancy. If the rows are equal,
   each actual value transfers to the other side. Conversely two empty
   rows agree, and a shared edge determines both rows by single-valuedness.
   This last step would fail for rows $\{0,1\}$ and $\{0\}$.
2. [Compare restrictions](src/partial_map_max_agreement.miz#L376-L556).
   For $x\in U$, the product bounds ensure that every value at $x$
   survives restriction to $U\times B$. In the other direction, decompose
   an arbitrary member of the rectangle into its two coordinates. Row
   equality at the first coordinate gives the same membership in both
   graphs. Extensionality gives equality of the restricted sets.
3. [Chain row equalities](src/partial_map_max_agreement.miz#L558-L646).
   At each key in the intersection, compare membership of the same
   candidate edge through the middle graph. This also covers an empty
   middle row.
4. [Supply all five sets](src/partial_map_max_agreement.miz#L648-L784).
   The first three cuts separate the two cases and their disjunction in
   $A$. The other two use the same disjunction with $T$. The theorem
   states the tests in graph notation and uses no default output.

## Scope and evidence

The read-only screen covered 290 saved Base attempts in 47 series,
including 169 nonzero exits, historical Foundation sources and local
drafts. No equivalent result or STOP was found. B32 concerned composition
of total maps. B44 tests membership of the two endpoints of an edge in
one subset. The occupancy, row and product arguments reuse local blocks
from B37. Only the existing `.relations` and `.subset` definitions are
imported.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement | `f915aa6fd0ed342962dd154b26da3477d64d67f1e236887ab4e01105d48165f5` |
| Module | `874b2d04b3cb88ce51d045ad665b9c600dcbdf8fdd9ab51364d5aaf2df1e7a53` |

Run 001 used the fixed six-atom limit. Locked/offline metadata and
verification both exited 0 with empty stderr. All seven input hashes
were unchanged. Separate finite checks on labeled carriers of sizes
0 through 3 covered 5,278 pairs, 40,600 restriction tests and 287,334
triples. These checks carry no proof credit.

Isolated draft only. No replay, combined verification, import-authority
change, pin change, Kernel or TCB change, admission or coverage claim.
