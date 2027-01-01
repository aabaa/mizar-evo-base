# MC1 and MC2 · Testing monotone conditions at maximal pairs

[MonotoneTestsAtProductMaximalPoints](src/maximal_tests.miz#L194) is one
original Base result for the [owner's MC group](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8280938392).
Let $R,S$ be partial orders on $A,B$ and supply $U\subseteq A\times B$.
Assume crossing, so $(x,t),(s,y)\in U$ imply $(x,y)\in U$. On each axis
assume every occurring value lies below a maximal occurring value.
All comparisons are weak. A maximal pair belongs to $U$ and has no
different pair in $U$ weakly above it in both coordinates.

## From coordinates to pairs

For $(x,y)\in U$, choose maximal occurring values $c,d$ with $xRc,ySd$.
Their partners may be unrelated. [Cross](src/maximal_tests.miz#L206)
$(c,t)$ and $(s,d)$ to obtain $(c,d)\in U$. A different pair above
$(c,d)$ would improve at least one maximal coordinate. Thus $(c,d)$ is
maximal and covers $(x,y)$, possibly by equality. The
[coverage proof](src/maximal_tests.miz#L248) derives `product_coverage`
from `coordinate_coverage` inside the module.

## MC1

* For a supplied [downward-closed](src/maximal_tests.miz#L568)
  $H\subseteq U$, $U\subseteq H$ iff every maximal pair of $U$ belongs
  to $H$. Inclusion gives the forward implication. Conversely, the
  covering pair $(c,d)$ belongs to $H$, so $(x,y)$ belongs to $H$.
* For a supplied [upward-closed](src/maximal_tests.miz#L692)
  $K\subseteq U$, $K$ is nonempty iff it contains a maximal pair of $U$.
  Start with any member of $K$. Its covering pair lies in $K$ by upward
  closure. Conversely the maximal pair itself witnesses nonemptiness.

The [pair decomposition](src/maximal_tests.miz#L556) uses the Cartesian
product membership law for arbitrary members of $U$. Each test has its
own closure hypothesis. Neither test needs the other.

## MC2

Supply $C\subseteq A$ and $D\subseteq B$, upward closed among occurring
values on their respective axes. Membership outside those values is
irrelevant. The following conditions are equivalent.

1. Some $(x,t)\in U$ has $x\in C$, and some $(s,y)\in U$ has $y\in D$.
2. A single maximal $(c,d)\in U$ has $c\in C$ and $d\in D$.

[Cross the two occurrences](src/maximal_tests.miz#L450) to obtain $(x,y)$.
[Lift this pair](src/maximal_tests.miz#L361) by coverage. Then $xRc$ gives
$c\in C$ and $ySd$ gives $d\in D$. [Conversely](src/maximal_tests.miz#L492),
use $(c,d)$ for both occurrences. This argument is independent of MC1.

On two copies of $0<1$, the two points $(1,0),(0,1)$ alone show why
crossing matters for $C=D=\{1\}$. The coordinate tests hold separately
and the joint one fails. Even with crossing, arbitrary upward subsets
of the product can be disjoint. On $\{0,1\}\times\{0\}$ with equality
orders, the two singleton subsets are upward closed.

If $U$ is empty, coverage and both sides of the downward equivalence
hold vacuously. Both sides of the upward equivalence are false, as are
both sides of MC2. No maximal set, projection set, or general existence
principle is required.

## Comparison record

The point predicates and forward argument follow
[PT, Base #178](https://github.com/aabaa/mizar-evo-base/blob/92b24912278179113d5f7f0fae937c9e781b925d/foundation/src/cofinal_product.miz#L118).
The predecessor step follows the first implication of
[MX2, Base #175](https://github.com/aabaa/mizar-evo-base/blob/e22c622e30cdda798ee9e8e56265589f30878bd0/foundation/src/downward_cofinal.miz#L65)
pointwise, without supplying a set of all maximal points. Neither draft
is imported. Only `.relations` and `.subset` are used.

| Saved comparison | Source SHA-256 | Evidence archive SHA-256 |
| --- | --- | --- |
| PT, audit 2984 | `889e5d75af950a6ee612547279ec453ea83ded41f0ea7be1b64b5879d91e8502` | `65a34fbe76db668bf0e08ded5c6c24f8f8ae58eae9d0db8cd3603845abb731a3` |
| MX2, audit 2976 | `0d98771456d6dbb7a4a3b5be6daa45c75d235413cb56b65b5e6884a5bb6ae2c4` | `1d7e433180cbb60e581a92dae22334f6f5eb12a0a2e4a138ad24dfd72452b729` |

The sole locked, offline MC comparison succeeded on processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. All seven inputs were unchanged
across the run. Six came from Base `966bd357269e7e20ad62211fa444f634ef034749`.
The seventh was `src/maximal_tests.miz`, SHA-256
`90eb0cca83f0dbbb3788235a8e8b8af0b827245c3a15cdbf5ffe9cffb8da7b49`.
All 122 justifications fit the six-atom limit by static count.
Supplementary checks covered 21,025 labelled poset rectangles through
size three per axis, including 576 empty cases. Independent audit and
formal admission remain pending.
