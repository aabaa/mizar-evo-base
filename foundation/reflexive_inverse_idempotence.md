# B47 · A right inverse on the image

[ReflexiveInverseIdempotence](src/reflexive_inverse_idempotence.miz#L113-L162)
is an original Base draft for [Formal #39, B47](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8238908194).
The first and only isolated comparison passed. Independent review is pending.

Let $f:A\to B$ and $g:B\to A$ be total maps on arbitrary sets.
Write $fg=f\circ g$. Then

$$
fgf=f \quad\Longleftrightarrow\quad
\forall b\in f[A],\quad f(g(b))=b.
$$

Under this condition, put $p=fg$, $q=gf$ and $h=gfg$. Then

$$
p^2=p,\quad q^2=q,\quad
\operatorname{Fix}(p)=f[A],\quad
\operatorname{Fix}(q)=g[f[A]].
$$

The same two composites are obtained with $h$ in place of $g$, and
both inverse equations hold for the new pair.

$$
fh=p,\quad hf=q,\qquad fhf=f,\quad hfh=h.
$$

## Why the replacement matters

On $A=B=\{0,1,2\}$ take the following maps.

| Input | $f$ | $g$ | $p$ | $q$ | $h$ |
| --- | --- | --- | --- | --- | --- |
| 0 | 0 | 1 | 0 | 1 | 1 |
| 1 | 0 | 2 | 1 | 1 | 2 |
| 2 | 1 | 0 | 0 | 2 | 1 |

Here $p$ fixes both values of $f$. Since $2$ lies outside $f[A]$,
the image test leaves $g(2)$ unconstrained. In this example $g(2)=0$
lies outside $\operatorname{Fix}(q)=\{1,2\}$ because $q(0)=1$.
Replacing $g$ by $h$ changes the value at 2 to 1.
Thus $fgf=f$ allows $gfg\ne g$ and $g[f[A]]$ can be smaller than $g[B]$.

## Reading the proof

The public statement expands every graph condition. In the proof,
`composes(U,V,W)` means traverse U first, then V, with exactly the
edges of W. A loop at a point is membership of the diagonal pair in
the graph. The product bounds exclude loops outside the carrier.

1. [Compose](src/reflexive_inverse_idempotence.miz#L250-L464) separates
   paths inside the product of their endpoint carriers and proves
   totality and uniqueness. [Result](src/reflexive_inverse_idempotence.miz#L1191-L1265)
   takes three such graphs, $P\subseteq B\times B$ for $p$,
   $Q\subseteq A\times A$ for $q$ and $H\subseteq B\times A$ for $h=gp$.
   These exist before testing the equation.
2. [Necessity and Sufficiency](src/reflexive_inverse_idempotence.miz#L720-L839)
   compare $pf$ with $f$. Given $f(a)=b$, a path for $pf(a)=b$
   must start with that same value by single-valuedness of $f$.
   Hence $p(b)=b$. Conversely this loop supplies the required path,
   and single-valuedness of $p$ rules out any different endpoint.
3. [Normalize](src/reflexive_inverse_idempotence.miz#L1002-L1081)
   regroups $pf=f$ as $fq=f$. Then $p^2=(pf)g=p$ and
   $q^2=g(fq)=q$. For $h=gp$, one gets $hf=g(pf)=q$ and $fh=p^2=p$.
   Consequently $fhf=fq=f$ and $hfh=hp=gp^2=h$.
4. [Exact and RangeLaw](src/reflexive_inverse_idempotence.miz#L842-L999)
   identify the fixed sets by membership.
   Every loop of $p$ ends with an edge of $f$, and every output of
   $f$ has such a loop. Applying the same reasoning to $q^2=q$
   identifies its loops with its range. A value of $q$ has an
   intermediate witness in $f[A]$. Conversely any such witness and
   its preimage under $f$ give an edge of $q$.
   [Laws](src/reflexive_inverse_idempotence.miz#L1083-L1189)
   combines these facts under the original condition.

## Scope and evidence

The screen covered 289 saved Base attempts in 46 series, including 169
nonzero exits, historical Foundation sources and additional local drafts.
No equivalent theorem or prior stop was found.

- [#113](https://github.com/aabaa/mizar-evo-base/pull/113) assumes
  $t^3=t$ for one endomap. Applying that condition to a map alternating
  between the two carriers would also require $gfg=g$.
- B31 starts with a three-map identity forcing the first map to be
  injective. B35 and B42 compare restrictions on fixed sets or points
  of period dividing two. B42 also constructs $gfg$.
- B46 assumes an idempotent $e$ with $fe=f$ and restricts it to fibers.
  Here idempotence of $gf$ follows from the image test.

The local graph arguments come from B15 (the #96 path calculus) and
B30 (the range witness and loop argument). The only imports are the
existing `.relations` and `.subset` definitions.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement | `d62b7ec4d85545f6619584cc84d8ca8d61ad16266f6939e2474f70b2bab5d4d3` |
| Module | `b790ea913b216dd41aa5a2b854217def0e7f554910131f6ce1f1ef5b91acb739` |

Run 001 used the fixed six-atom limit. Locked/offline metadata and
verification both exited 0 with empty stderr. The seven input hashes
were unchanged. Separate finite checks covered 77,325 labeled map pairs
with both carrier sizes from 0 through 4. Of 9,175 satisfying the
equation, 6,114 had $gfg\ne g$. These checks carry no proof credit.

Isolated draft only. No replay, combined verification, new import
authority, pin change, Kernel or TCB change, admission or coverage claim.
