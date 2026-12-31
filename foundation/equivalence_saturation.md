# Upper and lower saturation by an equivalence

[EquivalenceSaturation](src/equivalence_saturation.miz#L37) is an original
Base theorem. It uses only [relations](src/relations.miz) and
[subset inclusion](src/subset.miz).

Let $E\subseteq A\times A$ be reflexive on $A$, symmetric and transitive.
Write $xEy$ for $(x,y)\in E$. A set $C$ is **$E$-closed** if $C\subseteq A$
and whenever $x\in C$, $y\in A$ and $xEy$, then $y\in C$.

For $U\subseteq A$, both constructors separate points of $A$.

| Constructor | Membership condition | Extremal property |
| --- | --- | --- |
| `upper_saturation(A,E,U)` | $x\in H(U)\iff x\in A\land\exists u\in U\ (xEu)$ | Least $E$-closed superset of $U$ |
| `lower_saturation(A,E,U)` | $x\in L(U)\iff x\in A\land\forall u\in A\ (xEu\Rightarrow u\in U)$ | Greatest $E$-closed subset of $U$ |

Reflexivity gives $U\subseteq H(U)$ by choosing $u=x$ and
$L(U)\subseteq U$ by testing $u=x$.

If $xEy$ and $xEu$ witnesses $x\in H(U)$, then $yEx$ and hence $yEu$.
Thus $H(U)$ is closed. Every closed superset of $U$ contains $u$ and
therefore also $x$, since $uEx$.

If $x\in L(U)$ and $xEy$, each $u\in A$ with $yEu$ satisfies $xEu$,
so $u\in U$. This proves closure of $L(U)$. For any closed $C\subseteq U$
and $x\in C$, every such neighbor of $x$ belongs to $C$ and hence to $U$.
Thus $C\subseteq L(U)$.

For example, take classes $\{0,1\}$, $\{2,3\}$ and $\{4\}$ with
$U=\{0,2,3\}$. Then $H(U)=\{0,1,2,3\}$ and $L(U)=\{2,3\}$.
For $U=\varnothing$ both sets are empty, including when $A=\varnothing$.

## Local verification

One isolated `mizar verify --locked --offline --message-format json`
comparison passed on Base `966bd357269e7e20ad62211fa444f634ef034749`
with processor `b909a5faba5cb31877c17e0d6f6359db3972eb55` and its
six-atom limit. The package contained only this theorem and its required
definitions. All seven input files retained their SHA-256 digests.
