# B57 · Image and fibers of the normalized map

[NormalizationImageFibers](src/normalization_image_fibers.miz#L115-L146)
is an original Base draft for [Formal #39, B57](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8240981136).
Its single isolated comparison passed. Independent review is pending.

Let $f:A\to B$ and $g:B\to A$ be total maps with $fgf=f$, where
$fg=f\circ g$. Put $I=f[A]$, $p=fg$ and $h=gp$. Then

$$
h|_I=g|_I,\qquad h[B]=g[I],\qquad
\forall x,y\in B,\quad h(x)=h(y)\iff p(x)=p(y).
$$

For example, let $A=\{0,1,2\}$ and $B=\{0,1,2,3\}$. Take
$f=(0,1,1)$ and $g=(0,2,1,1)$, listing values in input order.
Then $I=\{0,1\}$, $p=(0,1,1,1)$ and $h=(0,2,2,2)$.
Normalization drops the value 1 from the image of $g$. Both $p$ and
$h$ group the inputs into $\{0\}$ and $\{1,2,3\}$.

## Proof and witnesses

[Compose](src/normalization_image_fibers.miz#L214-L427) builds a graph
by separating paths inside the product of the endpoint carriers.
[Result](src/normalization_image_fibers.miz#L955-L1004) takes
$P\subseteq B\times B$ by traversing $G$ then $F$, and
$H\subseteq B\times A$ by traversing $P$ then $G$. Both graphs are
total and single-valued before imposing the equation. The only supplied
graphs are $F$ and $G$.

1. [Agreement](src/normalization_image_fibers.miz#L443-L584).
   Given $u\in I$, take $t$ with $f(t)=u$. Then
   $p(u)=fgf(t)=f(t)=u$, so $h(u)=g(u)$.
2. [Image](src/normalization_image_fibers.miz#L586-L681).
   For $z=h(x)$, the witness $u=p(x)=f(g(x))$ lies in $I$ and
   $g(u)=z$. Conversely, given $u\in I$ with $g(u)=z$, the very
   same $u$ witnesses $h(u)=z$.
3. [Fibers](src/normalization_image_fibers.miz#L684-L851).
   If $u=p(x)$ and $a=h(x)$, then $g(u)=a$ and
   $f(a)=f(g(u))=p(u)=u$. Likewise $v=p(y)$ and $b=h(y)$ give
   $g(v)=b$ and $f(b)=v$. Applying $f$ to $a=b$ gives $u=v$.
   Applying $g$ to $u=v$ gives $a=b$. The graph statement quantifies
   over all four outputs, which exist for each input by totality.

## Scope and evidence

The screen covered 297 saved comparisons in 54 series, including 172
nonzero exits, plus historical Foundation sources and local drafts.
No equivalent target or STOP was found. [B47](https://github.com/aabaa/mizar-evo-base/pull/119)
constructs the normalization and identifies the image of $gf$. B29
tests injectivity on an intermediate image for arbitrary composition.
Here the equation recovers the intermediate value directly. B48
uniqueness remains solely in [#120](https://github.com/aabaa/mizar-evo-base/pull/120).
No B53, B56 or B58 claim or unresolved prerequisite is used.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement | `1113199733bdf98b1b76703ea94225900466c59bffeaeac3c5e0402e39fde826` |
| Module | `68c8e0d571fa0f500717c79a7b60a4ad617bf3a08b73e23d64a8c13b0dbfeb94` |

Run 001 used the unchanged six-atom limit. Locked, offline metadata
and verification each exited 0 with empty stderr. All seven input
digests stayed unchanged. Only the existing relations and subset modules
were imported. The graph arguments are local to this proof.

Two finite checks agreed on 9,175 qualifying pairs among 77,325 total
map pairs with each carrier size from 0 through 4. The fiber check
covered 137,652 ordered input pairs. These checks carry no proof credit.

Isolated draft only. No replay, combined verification, import authority,
Kernel, TCB, pin, admission or coverage change.
