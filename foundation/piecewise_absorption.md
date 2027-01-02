# N11M12 · Absorption by a piecewise normalization

[PiecewiseAbsorption](src/piecewise_absorption.miz#L343-L431) is an original
Base comparison. It passed its sole offline verification. Independent
review is pending.

Let $F:A\to B$ and $G,H:B\to A$ be total maps. Write $E=G\circ F$
and $D=H\circ F$ and assume $F\circ E=F=F\circ D$. For each supplied
subset $W$ of $A$, let $T_W$ use $E$ on $W$ and $D$ outside $W$.
The graph hypotheses specify the two switches $T=T_U$ and $S=T_V$.
The theorem derives their totality, uniqueness and preservation of $F$.

For a nonempty fibre $C$ of $F$, write $e=E(x)$ and $d=D(x)$ for
$x\in C$. They are independent of $x$ and both lie in $C$. The exact
tests on $C$ are

$$
\begin{aligned}
(T_U\circ T_V)|_C=T_U|_C
 &\iff e=d\ \lor\ \forall x\in C,\ (T_V(x)\in U\iff x\in U),\\
(T_V\circ T_U)|_C=T_V|_C
 &\iff e=d\ \lor\ \forall x\in C,\ (T_U(x)\in V\iff x\in V).
\end{aligned}
$$

Each global identity holds exactly when its test passes on every fibre.
In the graph formulation, $S(x)=z$ leads to a comparison of the entire
$T$-rows at $x$ and $z$. For total functions these rows agree exactly
when $T(S(x))=T(x)$. The theorem gives this pointwise equivalence and
its universal form [for $T$](src/piecewise_absorption.miz#L376-L403)
and [for $S$](src/piecewise_absorption.miz#L404-L431).

## Reading the two tests together

Agreement fibres pass both tests. On a fibre with $e\ne d$, put
$P=U\cap C$ and $Q=V\cap C$. A constant choice means the subset is
empty or all of $C$. A mixed choice meets both sides.

| Choices on the fibre | $T_U$ absorbs $T_V$ | $T_V$ absorbs $T_U$ |
| --- | --- | --- |
| Both constant | Yes | Yes |
| Only $P$ constant | Yes | No |
| Only $Q$ constant | No | Yes |
| Both mixed and $P=Q$ | $e\in P,\ d\notin P$ | $e\in Q,\ d\notin Q$ |
| Both mixed and $Q=C\setminus P$ | $e\notin P,\ d\in P$ | $e\notin Q,\ d\in Q$ |
| Other mixed choices | No | No |

To derive the table, note that the first test requires membership in
$P$ to equal that of $e$ everywhere on $Q$ and that of $d$ everywhere
else in $C$. If $P$ is mixed these bits must differ, forcing $P=Q$
or $P=C\setminus Q$ with the indicated placements. Interchanging
the roles gives the second column of tests. Complementary mixed choices
cannot pass both. Thus on distinct-representative fibres mutual
absorption requires either two constant choices or the same mixed
choice containing $e$ and excluding $d$. Two constant choices may
select different representatives.

## Idempotence can hold while absorption fails

By the placement test of #240, $T_U$ is idempotent exactly when
$e\in U$ and $d\notin U$ on every mixed $U$-fibre with $e\ne d$.
The new theorem combines this condition with failure of the first
test. Under that placement condition, absorption fails exactly when
some such fibre contains an $x$ with $T_V(x)$ on the other side of
$U$. On that fibre this is equivalent to $x$ belonging to exactly one
of $U,V$. The theorem also gives the reverse failure criterion.

Take $A=\{0,1,2\}$, $B=\{b\}$, $F$ constant, $G(b)=0$ and $H(b)=1$.
Set $U=\{0\}$ and $V=\{0,2\}$. Both switches fix 0 and 1, so both
are idempotent. At 2 the two identities fail in opposite directions.

$$
T_U(T_V(2))=T_U(0)=0\ne 1=T_U(2),\qquad
T_V(T_U(2))=T_V(1)=1\ne 0=T_V(2).
$$

## Proof dependencies

The published sources, Git heads and saved comparison inputs matched
byte for byte. The module imports only `.relations` and `.subset` and
derives the needed parent results locally. N9M12 concerns agreement
of three normalizers and supplies no premise here.

| Parent | [Local proof lines](src/piecewise_absorption.miz) | Use |
| --- | --- | --- |
| [#226, 150–172](https://github.com/aabaa/mizar-evo-base/blob/e1ead1bba1fc784fb4a44b41f906eded5e74dc50/foundation/src/common_normal_form_region.miz#L150-L172) and [#240, 261–287](https://github.com/aabaa/mizar-evo-base/blob/0fba16d3d845829552874e2f44502b683423504d/foundation/src/piecewise_normalization_idempotence.miz#L261-L287) | 3–259, 344–374 | Preserve the total graph, path and preservation equations. Supply the same graph bound and both branch equivalences for each switch. |
| #226, 191–1019 | 432–1260, 2165–2233 | Recover both normalizations, the mixed products and the diagonal tests. Constancy transports each representative along an $F$-fibre. |
| #240, 1142–1383 | 1261–1503, 2300–2311, 2588–2607 | Construct a total single-valued switch. Apply the selected-row rule to $z=S(x)$ using preservation from lines 2236–2275. |
| #240, 1385–2044 | 1504–2163, 2320–2372, 2808–2819 | Use the diagonal tests to determine the fixed outputs. The resulting global mixed-fibre placement equivalence supplies the idempotence half of each failure criterion. |

[SharedOutput through CompareRows](src/piecewise_absorption.miz#L2376-L2521)
use uniqueness to show that the $e$-column is present exactly on the
chosen side or when $e=d$. Equality of rows forces this column to
agree. Conversely the test supplies a common $e$ or a common $d$,
which determines the whole row.
[PointwiseTest and GlobalTest](src/piecewise_absorption.miz#L2524-L2746)
apply the comparison to the transported choices and use totality of
$E,D$ to supply both representatives for every inner edge.
[OneDirection and Result](src/piecewise_absorption.miz#L2749-L2880)
combine both criteria and instantiate them in each order.

## Comparison record

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| #226 | `93d07e0c38e9be7fb4f7e3460bd15508e415d2f0fbfa5cfba4daf7fbbee9f2c9` |
| #240 | `030914018b6b3ef88d4e39659e69ed67c68aeec12d9bb4a89858622eb3ba1952` |
| Statement | `7d4c9236f19586c3a36d773cf46b46532f4eae89b0c014068778712361c4a6d8` |
| Module | `7ba19ec9c477df27dc92348546b8d2bd4d70da0452cd1a204dfec22ebf2350e0` |

The sole locked offline comparison returned exit 0, JSON success and
empty stderr. All seven read-only files and the executable retained
their hashes. All 491 static estimates were at most six atoms. The
processor supplies no per-step counts. The local screen covered 794
theorem names including stopped drafts.

A supplemental check covered 33,493 patterns for carrier sizes zero
through four. Counting codomain labels and return maps off the image
gives 143,617,545 qualifying choices of $F,G,H,U,V$. In 3,425,736 of
these both switches were idempotent and neither absorbed the other.
The table and example are consequences of the proved tests. The finite
check carries no proof credit.

Comparison only. No replay, admission, pin, signature, solver, Kernel,
TCB, shared environment or merge change.
