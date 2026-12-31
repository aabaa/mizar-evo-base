# B46 · Restricting an idempotent to a fiber

[IdempotentFiberRestriction](src/idempotent_fiber_restriction.miz#L140-L172)
is an original Base draft for [Formal #39, item 6](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8236430648).
Its single isolated comparison passed. Independent review is pending.

Let $e:A\to A$ and $f:A\to B$ satisfy $e^2=e$ and $f\circ e=f$.
Write $I=\{x\in A:e(x)=x\}$. For every $b\in f(A)$, put
$U=\{x\in A:f(x)=b\}$. Then $e$ restricts to an idempotent
$r:U\to U$ and

$$
\operatorname{Fix}(r)=r(U)=U\cap I,\qquad f(I)=f(A).
$$

The first equality describes points of **A**. The last compares two
sets of values in **B**. Every inhabited fiber contains a fixed point.
No surjectivity, choice of representatives or quotient is required.

## Bounded construction

Write E and F for the two graphs. The private cuts defining I and U
both separate elements of A. The theorem constructs two graphs by
intersection and proves their bounds, totality, uniqueness and exact
rows using [KeepRows](src/idempotent_fiber_restriction.miz#L240-L371).

* **Restrict f to I.** Take $H=F\cap(I\times B)$. If $f(x)=b$, the
  equation $f\circ e=f$ factors this edge through $c=e(x)$. Idempotence
  gives $e(c)=c$, so $(c,b)\in H$. Every edge of H already belongs to F.
  This proves [equality of ranges](src/idempotent_fiber_restriction.miz#L490-L667).
* **Restrict e to U.** If $x\in U$, then $f(e(x))=f(x)=b$, so the
  [square cut](src/idempotent_fiber_restriction.miz#L872-L945)
  $R=E\cap(U\times U)$ retains the whole row at x. Each output has
  a loop in R. Conversely each loop witnesses its own membership in the
  range. The [diagonal and range calculation](src/idempotent_fiber_restriction.miz#L670-L869)
  proves both equalities with $U\cap I$ and the square law for R.
* **Witness the intersection.** For each b in the range of F,
  [Trace](src/idempotent_fiber_restriction.miz#L948-L1001) gives
  $t\in U\cap I$ with $(t,b)\in H$. The witness is local to b.

## What is constant on the fiber?

Take $A=\{0,1,2,3\}$ and $B=\{a,b,c\}$. In order of input, let
$e=(0,1,0,3)$ and $f=(a,a,a,b)$. On the fiber of a, **f is constant**.
The restriction of e fixes 0 and 1 and sends 2 to 0. It acts as the
identity exactly on the fixed part $\{0,1\}$. Globally $I=\{0,1,3\}$
and $f(I)=\{a,b\}$, with c outside the image.

## Scope and evidence

B41 decomposes composite fibers. B42 compares fixed points of squared
opposite composites. [#90](https://github.com/aabaa/mizar-evo-base/pull/90)
identifies the ambient fixed set with the image of an idempotent.
[#103](https://github.com/aabaa/mizar-evo-base/pull/103) starts with a
stable subset. B46 derives stability for the constructed fibers and
connects their fixed points to the global image of f. The proof reuses
B41's bounded cut, B36's evaluation and projection steps, and the
loop and range argument of #103 locally. Only the existing definitions
in `.relations` and `.subset` are imported.

The screen covered 288 earlier attempts in 45 series, including 169
nonzero exits, historical Foundation revisions and additional drafts.
No equivalent theorem or STOP was found. No old comparison was replayed.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement | `b795f855eb92e11551f05de2c7505411d0ad9a83e403d7c87c3b1a39e09e2df9` |
| Module | `a6dbd563a8f55e4540fc2089da90b5b404ce959e7d0d28ec6d55da353a839742` |

Run 001 used the unchanged six-atom limit. Locked/offline metadata and
verification both exited 0 with empty stderr. All seven input hashes
matched before and after. Separate finite checks for labeled sizes
$0\le |A|\le 5$ and $0\le |B|\le 4$ covered 22,519 compatible pairs,
51,626 nonempty fibers and 28,586 empty fibers. The finite checks carry
no proof credit.

Isolated draft only. No change to pins, import authority, Kernel, TCB
or admission. No combined verification or coverage claim.
