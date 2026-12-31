# B139 · Composition of two pairs of branches

[SeparatedComposition](src/separated_composition.miz#L50) is an original Base
result for arbitrary binary relations. Write $R;S$ for traversal through $R$
first and $S$ second. Put $P_{ij}=R_i;S_j$, $D=P_{11}\cup P_{22}$ and
$F=(R_1\cup R_2);(S_1\cup S_2)$.

$$
F = (P_{11}\cup P_{22})\cup(P_{12}\cup P_{21}).
$$

$$
F=D \quad\Longleftrightarrow\quad
P_{12}\subseteq D \ \land\ P_{21}\subseteq D.
$$

The source states these laws for all endpoints $x,z$.
[ViaDef](src/separated_composition.miz#L22) asks for a middle point $y$
with $(x,y)\in R$ and $(y,z)\in S$. The first edge already places $y$ in
the range of $R$, as [Join](src/separated_composition.miz#L61) proves.
There is no common carrier or functionality requirement.

## Why the two inclusions are exact

For a path in $F$, keep the same middle point while choosing which $R_i$
contains the first edge and which $S_j$ contains the second. These choices
are independent. Conversely, enlarging each factor to its union preserves
any witness. [SplitFirst](src/separated_composition.miz#L128) and
[SplitLast](src/separated_composition.miz#L175) make the two choices in
turn, giving the [four terms](src/separated_composition.miz#L222).

If $F=D$, every cross path ends at a pair in $D$. Conversely, if both
cross terms lie in $D$, the expansion gives $F\subseteq D$ and already
includes $D$. The [criterion](src/separated_composition.miz#L250) uses
[covered](src/separated_composition.miz#L38) for each inclusion. Only
the endpoints must agree.

## Separation and the overlap exception

A sufficient condition is

$$
\operatorname{ran}(R_1)\cap\operatorname{dom}(S_2)=\varnothing
\quad\text{and}\quad
\operatorname{ran}(R_2)\cap\operatorname{dom}(S_1)=\varnothing.
$$

A cross witness would belong to the corresponding intersection. Hence
both cross terms are [empty](src/separated_composition.miz#L334), and
[separation implies equality](src/separated_composition.miz#L385).

**Both intersections can be nonempty while equality holds.** Take distinct
points $a,d,m,n,u,v,b,e$ and the following edges.

| Branch | First relation | Second relation |
| --- | --- | --- |
| 1 | $R_1=\{(a,m),(a,u)\}$ | $S_1=\{(n,e),(u,b)\}$ |
| 2 | $R_2=\{(d,n),(d,v)\}$ | $S_2=\{(m,b),(v,e)\}$ |

The cross path through $m$ gives $(a,b)$, already reached through $u$
in branch 1. The cross path through $n$ gives $(d,e)$, already reached
through $v$ in branch 2. Thus $P_{12}=P_{11}=\{(a,b)\}$ and
$P_{21}=P_{22}=\{(d,e)\}$. Neither overlap adds an endpoint pair.

Either inclusion can also fail on its own. With only $R_1=\{(a,m)\}$
and $S_2=\{(m,b)\}$ nonempty, $D$ and $P_{21}$ are empty while $P_{12}$
contains $(a,b)$. Swapping both branch indices gives the other failure.
These examples are finite checks accompanying the general proof.

## Isolated comparison

The sole locked, offline comparison on fixed processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned exit 0 and empty stderr.
The six support files match successful B138 and Base
`966bd357269e7e20ad62211fa444f634ef034749` byte for byte. The only root
imports relations and subset. Both are leaves. All seven inputs and the
processor executable were unchanged. The six-atom audit was static.
Formal admission remains on hold.

| File | Bytes | SHA-256 |
| --- | ---: | --- |
| separated_composition.miz | 13676 | 2411787ce94181d6bfa30c9016a2db4cdbe7f702718dbc38999707837e9edbde |
| verify.stdout | 94 | afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7 |
| verify.stderr | 0 | e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855 |
