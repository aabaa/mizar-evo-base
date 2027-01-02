# N5M08 · When composition loses a difference

[CompositionDifferenceObstruction](src/composition_difference_obstruction.miz#L49)
is an original Base result for fixed $R\subseteq A\times B$ and
$S,T\subseteq B\times C$. Follow $R$ first. Write
$D_{S,T}=(S\setminus T)\circ R$ and
$E_{S,T}=(S\circ R)\setminus(T\circ R)$.

The [pointwise result](src/composition_difference_obstruction.miz#L121) is

$$
(x,z)\in D_{S,T}\setminus E_{S,T}
\iff
\exists b,c\in B\quad
b\ne c\ \land\ (x,b),(x,c)\in R\ \land\
(b,z)\in S\setminus T\ \land\ (c,z)\in T.
$$

Call the right side $O_{S,T}(x,z)$. The [two witnesses](src/composition_difference_obstruction.miz#L18)
share both endpoints. **The edge $(c,z)$ may also belong to $S$.**

* [From a lost path](src/composition_difference_obstruction.miz#L129),
  keep its middle $b$. It gives an $S$ path, so exclusion from $E_{S,T}$
  requires a $T$ path. Its middle $c$ differs from $b$ because
  $(b,z)\notin T$. Lines 171–198 prove distinctness and supply both witnesses.
* [From the witnesses](src/composition_difference_obstruction.miz#L206),
  $b$ puts $(x,z)$ in $D_{S,T}$ and $c$ excludes it from $E_{S,T}$.

## Fixed inputs

The [criterion](src/composition_difference_obstruction.miz#L248) combines
this result with $E_{S,T}\subseteq D_{S,T}$. Thus $D_{S,T}=E_{S,T}$
exactly when $O_{S,T}$ is absent at every endpoint pair. Applying the
[same criterion in both orders](src/composition_difference_obstruction.miz#L327) gives

$$
(D_{S,T}=E_{S,T}\ \land\ D_{T,S}=E_{T,S})
\iff
\forall x,z\quad \neg O_{S,T}(x,z)\ \land\ \neg O_{T,S}(x,z).
$$

For example, let $R=\{(x,b),(x,c)\}$ with $b\ne c$ and take
$S=\{(b,z),(c,z)\}$, $T=\{(c,z)\}$. The shared edge removes $(x,z)$
in the forward direction. The reverse difference is preserved since
$T\subseteq S$. With the same branching $R$, taking $S=T$ preserves
both differences. Empty carriers are allowed.

## Relation to #137

The isolated root reproduces the [path and difference definitions](https://github.com/aabaa/mizar-evo-base/blob/86a2dadb4cff6c9ed7a211695472b97f98225933/foundation/src/composition_difference.miz#L5-L16)
from B138 in [Base #137](https://github.com/aabaa/mizar-evo-base/pull/137)
at lines 5–16. [Lines 65–119](src/composition_difference_obstruction.miz#L65)
derive its [unconditional inclusion](https://github.com/aabaa/mizar-evo-base/blob/86a2dadb4cff6c9ed7a211695472b97f98225933/foundation/src/composition_difference.miz#L52-L106)
locally. A path with no competing path keeps its own middle after subtraction.
Line 261 specializes that inclusion and line 269 uses it to obtain the
pointwise equality test. The carrier bounds specify the inputs. The path
predicate itself restricts intermediates to $B$.

B138's preservation predicate quantifies over **all** bounded second
factors. Its forward implication assumes right-uniqueness and its reflection
requires a supplied point of $C$. Here the [equality predicate](src/composition_difference_obstruction.miz#L35)
holds $S,T$ fixed and quantifies only over endpoints. Neither of those
additional hypotheses is used.

## Comparison scope

The sole locked, offline comparison used Base
`966bd357269e7e20ad62211fa444f634ef034749` and fixed processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. It returned exit 0,
JSON success and empty stderr. The six support files match B138.
All seven input hashes were unchanged. The root's SHA-256 is
`b93ac78591bccb165e3e6d1b56fc770b0d157fb9fee55aead3fbf61fbe9eb8cc`.

The six-atom review was static. The verifier emitted no per-step trace.
This comparison covers the isolated root with its two imports.
Formal admission remains on hold.
