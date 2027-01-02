# N6M09 · When switching normalizers is idempotent

[PiecewiseNormalizationIdempotence](src/piecewise_normalization_idempotence.miz#L260-L312)
is an original Base comparison for [Formal #39, item 9](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8294648146).
The sole offline comparison passed. Independent review is pending.

Let $F:A\to B$ and $G,H:B\to A$ be total maps with $FGF=F=FHF$.
Products act from right to left. Put $E=GF$ and $D=HF$. For a supplied
$U\subseteq A$, let $T$ use $E$ on $U$ and $D$ on $A\setminus U$.
The proof derives totality and uniqueness of $T$ from its graph bound
and the two branch equations.

**$T^2=T$ if and only if every fibre that meets both sides and has
distinct representatives satisfies $e\in U$ and $d\notin U$.**
Here $e=E(x)$ and $d=D(x)$ for any $x$ in the fibre. Both belong to it.
On an agreement fibre $T$ is constant with value the common representative,
which it fixes. On a one-sided fibre the selected representative belongs
to that same side, so idempotence is automatic there too.

For a fibre meeting both sides with $e\ne d$, both outputs occur.

| $e\in U$ | $d\in U$ | $T(e)$ | $T(d)$ | Behaviour on the fibre |
| --- | --- | --- | --- | --- |
| Yes | No | $e$ | $d$ | Idempotent |
| Yes | Yes | $e$ | $e$ | An outside input moves from $d$ to $e$ on its second step |
| No | No | $d$ | $d$ | An inside input moves from $e$ to $d$ on its second step |
| No | Yes | $d$ | $e$ | Nontrivial two-cycle |

For example, let $F$ be constant on $\{0,1,2\}$ with representatives
$e=0$ and $d=1$. Choosing $U=\{0\}$ fixes both outputs. Choosing
$U=\{1\}$ exchanges them. Choosing $U=\{0,1\}$ sends $2$ to $1$
and then to $0$, so failure of idempotence need not produce a two-cycle.

## Dependencies and proof

The saved comparison sources match both published archives and Git heads
byte for byte. The seven-input package imports only `.relations` and
`.subset`. The proof rederives the needed parent steps locally.

| Saved source | [Local lines](src/piecewise_normalization_idempotence.miz) | Use |
| --- | --- | --- |
| [#214, lines 130–153](https://github.com/aabaa/mizar-evo-base/blob/0215499bb0e0539e0ddd8ca9bf9606e661749e92/foundation/src/normalization_representative_change.miz#L130-L153) and [#226, lines 150–173](https://github.com/aabaa/mizar-evo-base/blob/e1ead1bba1fc784fb4a44b41f906eded5e74dc50/foundation/src/common_normal_form_region.miz#L150-L173) | 261–287 | Retain the graph bounds, totality and uniqueness for $F,G,H$, the exact paths defining $E,D$ and the equations $FE=F=FD$. Add $U,T$ and the switch. |
| #214, 175–685 | 314–824, 2058–2077 | Derive both total maps, preservation of $F$ and equality of fibres. Lines 1748–1798 place $e,d$ over $F(x)$. |
| #214, 687–850 | 826–990, 2078–2089 | Transfer specified outputs across fibres and obtain $ED=E$ and $DE=D$. |
| #226, 870–953 | 992–1075, 2090–2098 | The mixed products give $D(e)=e\iff e=d$ and $E(d)=d\iff e=d$. The opposite branches use these tests at lines 1386–1487. |
| #226, 955–1018 | 1077–1140, 2103–2114 | Constancy transfers both representatives to every input in the fibre before the switch at lines 1310–1383. |

[The representative calculation](src/piecewise_normalization_idempotence.miz#L1386-L1487)
gives $T(e)=e\iff e\in U\lor e=d$ and $T(d)=d\iff d\notin U\lor e=d$.
It also gives both directed edges and distinctness in the cycle case.
The agreement tests remain internal to this calculation.

[The local proof](src/piecewise_normalization_idempotence.miz#L1490-L1861)
shows that exactly the representatives used on the fibre must be fixed.
If a used representative lies across the boundary, it witnesses that
the fibre meets the other side. This yields the single implication in
the local criterion, covering agreement and one-sided fibres as well.
[The global proof](src/piecewise_normalization_idempotence.miz#L1864-L2180)
applies the criterion to every pair of outputs. Conversely, totality
supplies both representatives at each input, and every input belongs
to its own fibre. For a total function, fixing every output is equivalent
to $T^2=T$.

## Comparison record

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| #214 module | `044807b85425438220e01e439ec62dc790d82508edbc57666c7f8b04d12835a1` |
| #226 module | `93d07e0c38e9be7fb4f7e3460bd15508e415d2f0fbfa5cfba4daf7fbbee9f2c9` |
| Statement | `f285e2c134623ceb01a0c4c67fac00f7d2ce323b18341be78d3ad19097e226b6` |
| Module | `030914018b6b3ef88d4e39659e69ed67c68aeec12d9bb4a89858622eb3ba1952` |

The locked offline comparison returned exit 0, JSON success and empty
stderr. All seven inputs and the executable retained their hashes.
The six-atom limit stayed fixed. All 372 static estimates were at most
six. The verifier supplies no per-step counts.

A local screen of 720 theorem names including stopped drafts found no
matching objective. A separate finite check for carrier sizes zero
through four counted all 9,145,165 qualifying choices of $F,G,H,U$,
including 5,795,771 idempotent switches and 1,769,618 with a two-cycle.
These checks carry no proof credit.

Comparison only. No replay, admission, pin, signature, shared environment,
solver, Kernel, TCB or merge change.
