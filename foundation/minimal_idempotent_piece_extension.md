# N8M10 · Least enlargement for an idempotent switch

[MinimalIdempotentPieceExtension](src/minimal_idempotent_piece_extension.miz#L392-L489)
is an original Base result for [Formal #39, item 10](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8297375190).
The sole comparison passed. Independent review is pending.

Let $F:A\to B$ and $G,H:B\to A$ be total functions. Write $E=GF$ and
$D=HF$, with $FE=F=FD$. On each nonempty $F$-fibre $C$, the values
$e_C=E(x)$ and $d_C=D(x)$ are independent of $x\in C$ and lie in $C$.
For $U\subseteq A$ let $T_U$ use $E$ on $U$ and $D$ elsewhere.

A solution is a region $U\subseteq W\subseteq A$ for which $T_W$ is
idempotent and every fibre meeting both $U$ and its complement in $A$
still meets both sides of $W$. A competitor may split a formerly pure
fibre. Let $M$ consist of the originally mixed fibres with $e_C\ne d_C$.

**If any $C\in M$ has $d_C\in U$, no solution exists. Otherwise the
least solution under inclusion is**

$$
V=U\cup\{e_C:C\in M\}.
$$

The theorem takes $V$ and its switch graph as supplied. The membership
equation at lines 438–442 uses an input $x$ in an originally mixed fibre
with $E(x)=y$ and $D(x)\ne y$. It does not assume either bound on $V$,
fibre preservation, idempotence or minimality. The proof derives those
conclusions, with feasibility required for preservation in the forward
direction and for idempotence. No collection of fibres is needed in the
formal statement.

## Dependence on Base #240

The [saved parent source](https://github.com/aabaa/mizar-evo-base/blob/0fba16d3d845829552874e2f44502b683423504d/foundation/src/piecewise_normalization_idempotence.miz)
matches the Git object, published archive and frozen #240 input byte for
byte. Both parent manifests passed (65 archived and 44 preflight entries).
Only `.relations` and `.subset` are imported. The new proof derives the
criterion locally using the parent's private definitions and inference
steps. No parent theorem is assumed.

| #240 lines | [N8M10 lines](src/minimal_idempotent_piece_extension.miz) | Use |
| --- | --- | --- |
| 3–259, 261–287 | 3–259, 392–445 | Retain the typed graphs, exact composition paths and preservation equations. The graph bound and both switch equivalences apply separately at each trial region. |
| 314–1140, 2058–2114 | 491–1317, 2223–2291 | Derive totality, preservation and constancy on fibres for both choices. The mixed products give the tests at the opposite representative. |
| 1143–1861 | 1320–2038 | Derive totality and uniqueness for the switch, then classify each fibre using both branch equations and the representatives that occur. |
| 1864–2043, 2115–2176 | 2041–2220, 2293–2371 | Combine the two directions. A switch is idempotent iff every mixed fibre with distinct representatives has its first representative inside and second outside. |

The proof separates the shared normalization argument in `Prepare` from
the switch argument in `Piecewise`. It uses the criterion twice.

1. [Necessity and lower bound](src/minimal_idempotent_piece_extension.miz#L2853-L3069).
   Apply `Piecewise` at an arbitrary solution $W$ (line 2869). Every
   original mixture persists, so $e_C\in W$ and $d_C\notin W$ for
   $C\in M$. Inclusion gives $d_C\notin U$, proving the obstruction.
   Totality of $D$ supplies the second representative for each required
   point, so $V\subseteq W$.
2. [Control of additions](src/minimal_idempotent_piece_extension.miz#L2374-L2849).
   If $y\in V\setminus U$ came from row $a$, preservation puts $y$
   over $F(a)$. At any $x$ sharing that value, transport both old side
   witnesses and both graph rows. Thus the fibre was mixed, $E(x)=y$
   and $D(x)\ne y$. Pure and agreement fibres receive no additions.
   In particular $D(x)\in V$ iff $D(x)\in U$ for every input. An inside
   witness for $V$ was either already inside or came from an old mixed
   fibre, and an outside witness was already outside. No new mixture arises.
3. [Sufficiency](src/minimal_idempotent_piece_extension.miz#L3073-L3511).
   Under the outside condition, $x$ itself witnesses the inclusion of
   $e_C$ and $d_C$ stays outside for $C\in M$. Every old inside witness
   survives. If an old outside witness moves inside, it is the distinct
   first representative, so $d_C$ replaces it. Every mixture at $V$ is old,
   hence the placements suffice by `Piecewise` at $V$ (line 3424) and
   `Stabilize` (lines 3355–3396).

For example, on a constant fibre $\{0,1,2\}$ with $e=0$ and $d=1$,
$U=\{2\}$ needs just $0$. With $U=\{1,2\}$ adding $0$ makes the
switch constant but loses the outside witness, and no solution exists.

## Comparison record

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| #240 head | `0fba16d3d845829552874e2f44502b683423504d` |
| #240 module | `030914018b6b3ef88d4e39659e69ed67c68aeec12d9bb4a89858622eb3ba1952` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement | `86714637be0c331ee36e3d7fb8eb0e3281593da8586bc3bedd22f8ea7d1f3aa3` |
| Module | `27168179d3162b9b5201101f0e702028e6759ef4e2d0c1250eb2e2d036cb5d9e` |

The locked offline verifier ran once. Its raw exit was 0, with JSON
success and empty stderr. All seven frozen inputs and the executable
retained their hashes. All 617 static atom estimates were at most six.
The processor does not report per-step counts. The saved packet includes
the stage exits, both input snapshots and the raw verifier streams.

The local inventory contained 751 theorem names. The new conclusion
concerns least enlargement under preservation of old mixtures. #240
classified a fixed region.

The finite supplement enumerated all fibre partitions on labelled
carriers of sizes zero through five, all representative pairs per fibre
and all initial regions. Direct composition tested 213,916 enlargements
across 28,951 cases. Of these cases, 20,683 were feasible and 8,268
blocked. In 4,688 blocked cases the proposed switch was idempotent but
lost a mixture. A separate six-point case required two additions.
These tests carry no proof credit.

Comparison only. No retry, admission, pin, signature, shared environment,
solver, Kernel, TCB or merge change.
