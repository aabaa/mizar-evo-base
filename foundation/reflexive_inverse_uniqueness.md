# B48 · When two reflexive inverses agree

[ReflexiveInverseUniqueness](src/reflexive_inverse_uniqueness.miz#L133-L189)
is an original Base draft for [Formal #39, B48](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8238908194).
Its first isolated comparison passed. Independent audit is pending.

Supply total maps $f:A\to B$ and $g,h:B\to A$ on arbitrary sets. Write
$fg=f\circ g$. Assume

$$
fgf=fhf=f,\qquad gfg=g,\qquad hfh=h.
$$

**If $gf=hf$ and $fg=fh$, then $g=h$.** The candidates are inputs.
There is no assertion that an inverse exists for arbitrary $f$ and
no use of choice.

## What each equality determines

Put $I=f[A]$, $J=g[B]$ and $K=h[B]$. The four fixed parts are

$$
\operatorname{Fix}(fg)=\operatorname{Fix}(fh)=I,\qquad
\operatorname{Fix}(gf)=J,\qquad \operatorname{Fix}(hf)=K.
$$

**Applying $f$ first** determines the restriction to its image.

$$
gf=hf \quad\Longleftrightarrow\quad g|_I=h|_I
       \quad\Longleftrightarrow\quad J=K.
$$

**Applying $f$ last** gives a pointwise test. If $fg=fh$, then for
every $b\in B$,

$$
g(b)=h(b) \quad\Longleftrightarrow\quad g(b)\in K
          \quad\Longleftrightarrow\quad h(b)\in J.
$$

Indeed, if $a=g(b)\in K$, then $h(f(a))=a$. Since $f(a)=f(h(b))$,
we obtain $a=h(f(h(b)))=h(b)$. The converse follows from membership
in the range of $h$. Exchanging the candidates gives the other test.
When $gf=hf$ as well, $J=K$, so every output passes the test.

## Why each equality alone falls short

Each tuple lists outputs in input order starting at 0. In each row
both carriers are the same initial segment, and all four inverse
equations hold.

| Equality | $f$ | $g$ | $h$ | Where they differ |
| --- | --- | --- | --- | --- |
| $gf=hf$ only | $(0,0,1)$ | $(0,2,0)$ | $(0,2,2)$ | At 2, outside $I=\{0,1\}$ |
| $fg=fh$ only | $(0,0)$ | $(0,0)$ | $(1,1)$ | Even at 0 in $I$, since $J=\{0\}$ and $K=\{1\}$ |

In the first row the two projections on $B$ have the same fixed part
but send 2 to different points. In the second row the common projection
on $B$ leaves the representative of the sole fiber undetermined.

## Reading the graph proof

The statement expands the three product bounds, totality, functionality
and both directions of every graph equation. In the proof,
`via(x,z,R,J)` traverses $R$ first and $J$ second. Restrictions compare
every possible edge at a key in $I$. The fixed sets use the existing
`graph_range` terms.

1. [Fixed and Parts](src/reflexive_inverse_uniqueness.miz#L335-L454)
   use a three-edge witness for $uvu=u$. For an edge $u(x)=z$,
   functionality forces the first intermediate value to be $z$.
   The remaining path fixes $z$ under $uv$. Every such loop ends in
   an output of $u$. Apply this to each of the four equations.
2. [Section through Criteria](src/reflexive_inverse_uniqueness.miz#L457-L727)
   compare the diagonal paths of $gf$ and $hf$. Equal composites give
   equal ranges $J=K$. For $b\in I$, the equation $g(b)=a$ is equivalent
   to $f(a)=b$ and $a\in J$, by the two loop laws. Thus equal ranges
   give equal restrictions. Conversely every path starting with $f$
   reaches a key in $I$, so its second edge transfers.
3. [Collapse through Transfer](src/reflexive_inverse_uniqueness.miz#L730-L917)
   prove the pointwise tests by transferring the path for $fg$ to
   one for $fh$ and using $hfh=h$, then exchanging $g$ and $h$.
   The explicit introductions in `Join`, `Output` and `Collapse` use
   the known middle point, source and first intermediate value.
4. [Identify and Unique](src/reflexive_inverse_uniqueness.miz#L920-L1033)
   transfer edges both ways. The bounds in $B\times A$ let the proof
   pass from agreement on pairs to equality of the sets $G$ and $H$.

## Comparison scope

The read-only screen covered 292 saved attempts in 49 series, including
169 nonzero exits, plus historical Foundation revisions and local drafts.
No equivalent target or STOP was found. B47 normalizes one candidate.
For a reflexive inverse that normalization returns the same map.
[#113](https://github.com/aabaa/mizar-evo-base/pull/113) treats a single
cubic endomap. B31 stopped before comparison and assumes a three-map
identity forcing injectivity. B32 concerns equalizer transport. B50
already treats agreement on the image under precomposition. The new
comparison links that restriction to both fixed parts and tests agreement
at arbitrary inputs using the opposite composite.

Run 001 used the fixed six-atom limit. Metadata and verification both
ran locked and offline, exited 0 and wrote no stderr. All seven input
digests were unchanged. Local path and rectangle arguments follow B47
and B50. Only the existing `.relations` and `.subset` definitions are
imported. No prior theorem was replayed.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement | `25a6688dc42d4c083089094c85554a906dd19d314aded8d5293308a822acf049` |
| Module | `7865f3619a0c269fd230792d839565250768510dcfcab9da68e0a0857e86f132` |

Separate finite checks covered all 27,021 ordered triples satisfying
the hypotheses with both carrier sizes from 0 through 4. Of these,
3,061 satisfied both equalities, 6,708 only $gf=hf$, 5,228 only $fg=fh$
and 12,024 neither. These checks carry no proof credit.

Isolated draft only. No combined verification, pin change, new import
authority, Kernel or TCB change, admission or coverage claim.
