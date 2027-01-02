# N10M10 · Greatest shrink for an idempotent switch

[MaximumIdempotentPieceShrink](src/maximum_idempotent_piece_shrink.miz#L505-L645)
is an original Base result. The sole comparison passed. Independent review is pending.

Let $F:A\to B$ and $G,H:B\to A$ be total functions. The supplied graphs
$E=G\circ F$ and $D=H\circ F$ satisfy $F\circ E=F=F\circ D$.
For $W\subseteq A$, the switch $T_W$ uses $E$ on $W$ and $D$ elsewhere.
A fibre $C$ of $F$ is mixed at $W$ if it meets both $W$ and $A\setminus W$.
The values $e_C=E(x)$ and $d_C=D(x)$ for $x\in C$ are constant on $C$
and belong to it.

Fix $U\subseteq A$. Write $M$ for the fibres mixed at $U$ with
$e_C\ne d_C$. A repair must keep **all** original mixed fibres mixed,
including those with equal representatives, and make the switch idempotent.

**A shrink is possible exactly when every $C\in M$ has $e_C\in U$.**
In that case the greatest solution under inclusion is

$$V=U\setminus\{d_C:C\in M\}.$$

The construction leaves pure fibres and agreement fibres unchanged.
Its maximum property holds even against competitors that split a pure fibre.
The theorem uses supplied regions and graphs throughout. The equation
[defining $V$](src/maximum_idempotent_piece_shrink.miz#L550-L557) removes
a point $y$ precisely when some original mixed row in $A$ has $D(x)=y$
and $E(x)\ne y$. It assumes neither success nor an inclusion bound on $V$.

## Comparison with expansion

For expansion, [Base #261](https://github.com/aabaa/mizar-evo-base/pull/261)
gives the least solution $P=U\cup\{e_C:C\in M\}$ when every relevant $d_C$
is outside $U$. Both directions permit equality with $U$.

| All relevant $e_C$ inside $U$ | All relevant $d_C$ outside $U$ | Feasible directions | Example $U$ |
| --- | --- | --- | --- |
| No | Yes | Expansion only | $\{2\}$ |
| Yes | No | Shrink only | $\{0,1\}$ |
| Yes | Yes | Both, with $P=V=U$ | $\{0\}$ |
| No | No | Neither | $\{1\}$ |

The examples use one fibre $\{0,1,2\}$ with $e=0$ and $d=1$.
In the last row, deleting $1$ gives a constant switch but loses the mixture.
The two obstructions can also occur on different fibres. For example, take
two triples with representatives $(0,1)$ and $(3,4)$ and $U=\{0,1,5\}$.
The first fibre blocks growth and the second blocks shrinking. If $M$ is
empty both tests hold vacuously.

## Proof and dependency use

Only `.relations` and `.subset` are imported. Both parent modules match
their Git objects, published archives and frozen inputs byte for byte.
The proof derives the needed results locally from the same definitions.

1. [Base #240](https://github.com/aabaa/mizar-evo-base/blob/0fba16d3d845829552874e2f44502b683423504d/foundation/src/piecewise_normalization_idempotence.miz)
   supplies the fixed-region criterion through the local derivation in
   [#261](https://github.com/aabaa/mizar-evo-base/blob/ecea1bbbfb7b4792ac176982c5051a6603f1d120/foundation/src/minimal_idempotent_piece_extension.miz).
   Lines 3–391 and 490–3513 of #261 are retained at 3–391 and 646–3669.
   [Prepare and Piecewise](src/maximum_idempotent_piece_shrink.miz#L2379-L2527)
   use both composition paths, both preservation equations, the mixed
   products, the graph bound and both switch equivalences. Idempotence
   is equivalent to placing $e$ inside and $d$ outside on every mixed
   fibre with distinct representatives.
2. [RequireFirst](src/maximum_idempotent_piece_shrink.miz#L3672-L3765)
   applies that criterion to any valid $W\subseteq U$. Retention forces
   $e_C\in W$ and $d_C\notin W$ for every $C\in M$. Thus a missing $e_C$
   precludes any shrink. [Upper](src/maximum_idempotent_piece_shrink.miz#L3967-L4088)
   uses totality of $E$ to recover the distinct first representative at
   each deletion witness. Every competitor omits each such point, so
   $W\subseteq V$.
3. [TraceCut through NoNewCut](src/maximum_idempotent_piece_shrink.miz#L3767-L3963)
   use #261's `TracePoint` with $D,E$ exchanged. Preservation places
   each deletion in its original fibre. Constancy transports both rows
   to every input in that fibre. Thus no $E$-value changes side, and no
   pure or agreement fibre loses a point. Every mixture at $V$ was already
   mixed at $U$.
4. [RemoveSecond and RetainBoth](src/maximum_idempotent_piece_shrink.miz#L4090-L4371)
   show that the original row excludes $d_C$ while $e_C$ stays inside
   under the feasibility condition. Every outside witness survives. If
   an inside witness is deleted, $e_C$ replaces it in the same fibre.
   [ConstructShrink](src/maximum_idempotent_piece_shrink.miz#L4373-L4492)
   uses `Piecewise` at $V$ and #261's `Stabilize` to conclude idempotence.
5. [ExpansionTest, ShrinkTest and FourCases](src/maximum_idempotent_piece_shrink.miz#L4494-L4725)
   use the two constructions as witnesses and the two necessary conditions
   to exclude all competitors on failure. The [final argument](src/maximum_idempotent_piece_shrink.miz#L4727)
   invokes #261's `Demand` and `Construct` explicitly. The two joint
   equivalences at lines 602–645 quantify over all competitors given the
   supplied canonical regions and switch graphs.

## Saved comparison

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| #240 head | `0fba16d3d845829552874e2f44502b683423504d` |
| #240 module | `030914018b6b3ef88d4e39659e69ed67c68aeec12d9bb4a89858622eb3ba1952` |
| #261 head | `ecea1bbbfb7b4792ac176982c5051a6603f1d120` |
| #261 module | `27168179d3162b9b5201101f0e702028e6759ef4e2d0c1250eb2e2d036cb5d9e` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement | `7e3c5548a50514882125e5fb9f9b06c9b76a0c3db0d365fb95fa64b7ee890aa8` |
| Module | `46d88a34afa232e75c887dbd6829a8e00099ca71f18cf40e49cfbca58179ec11` |

The locked offline comparison returned raw exit 0, JSON success and empty
stderr. All seven frozen files and the executable retained their hashes.
All 843 static atom estimates were at most six. The processor does not
emit per-step counts. The evidence packet includes the invocation, snapshots,
raw streams and individual exits. No replay, admission, pin change or merge.

The finite supplement enumerated labelled fibre partitions through size
five, all representative pairs and all initial regions. Direct composition
checked 213,916 shrinks and 213,916 expansions over 28,951 instances.
Both directions worked in 19,013 instances, each exclusive direction in
1,670, and neither in 6,598. Two further six-point cases tested two forced
deletions and separate obstructions. These checks carry no proof credit.
