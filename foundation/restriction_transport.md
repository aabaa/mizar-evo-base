# B59 · Restriction and image transport for a partial injection

[RestrictionTransport](src/restriction_transport.miz#L147-L183) is an
original Base draft. Its first and only isolated comparison passed.
External independent review remains pending.

Let $R\subseteq A\times B$ have at most one entry per row and per column.
Use the first inverse $I$ supplied by B55. For $U,V\subseteq A$, put

$$
D=U\cap\operatorname{dom}R,\quad W=R[U],\quad
F=R\cap(U\times B),\quad G=I\cap(W\times A).
$$

Then $G=F^{-1}$ and $I[W]=D$. The two round trips are

$$
G\circ F=\Delta_D,\qquad F\circ G=\Delta_W.
$$

The statement gives each composition by its two-edge membership test
for every pair of objects. Both factors are literal cuts of bounded
graphs, so they contain only ordered pairs. Every point of $D$ has
a value in $W$ and every point of $W$ has a preimage in $D$.
Thus the restriction gives a bijection between these two sets.

For the same image operation,

$$
R[U\cap V]=R[U]\cap R[V],\qquad
R[U\setminus V]=R[U]\setminus R[V].
$$

For $U,V\subseteq\operatorname{dom}R$,

$$
U\subseteq V\quad\Longleftrightarrow\quad R[U]\subseteq R[V].
$$

For example, take $A=\{a,b\}$, $R=\{(a,c)\}$, $U=\{a,b\}$ and
$V=\{a\}$. Both images are $\{c\}$. The source round trip fixes
only $a$, and image inclusion fails to detect $b\in U\setminus V$.

## Proof and witnesses

* [Cut, Range and Read](src/restriction_transport.miz#L186-L375)
  compute the image by taking the range of a row restriction. On any
  edge $(x,y)\in R$, one has $x\in U\iff y\in R[U]$. The forward
  witness is $x$. In reverse, column uniqueness identifies any witness
  for $y$ with $x$.
* [Recover and Match](src/restriction_transport.miz#L378-L526)
  apply that test to the reversed edge. A member of $D$ supplies an
  incoming edge of $I$ with its source in $W$. Conversely every such
  edge ends at an occupied member of $U$. The two cuts retain exactly
  opposite pairs.
* [Return and PairCuts](src/restriction_transport.miz#L530-L752)
  prove the path tests. On a path $xFyGz$, both $x$ and $z$ are
  outputs of $I$ at $y$, hence equal. Conversely, a witness for
  $x\in I[W]$ gives the two steps back to $x$. The other direction
  uses functionality of $R$ and the witnesses for $W=R[U]$.
* [Order](src/restriction_transport.miz#L755-L853) transfers each
  image witness along an inclusion. To reflect inclusion, take
  $x\in U$ and choose its existing output using the domain bound.
  The edge test for $V$ brings membership back to $x$.
* [Operations](src/restriction_transport.miz#L856-L1066) reads the
  four image tests at one input of each occupied column. Outside
  the range all four tests are false.

The [seven set witnesses](src/restriction_transport.miz#L1209-L1215)
are $F,G,W,Z=R[V],E=U\setminus V,L=R[U\cap V],N=R[E]$ in that order.
The image equations use all-object membership equivalences.
The bounded difference filter separates inside $U$.

## Dependencies and prior claims

B55's first inverse clause gives the rectangle bound, both uniqueness
conditions, reversal of each edge and the domain test using the range
of $I$. The theorem takes exactly that clause alongside the hypothesis on
$R$. For B55's unused second graph one may take the empty graph on $B$.
B59 constructs neither the original inverse nor B55's products.

The only imports are [relations](src/relations.miz) and
[subset](src/subset.miz). Local definitions follow the exact Base
blocks from B55, B38 and B43. B39 and B43 already give the intersection
and difference rules for existential preimages of functional relations.
Applying them to $I$ gives the corresponding image formulas. Here the
proof derives them from the same edge test used for restriction and
reflection. No separate novelty claim is made for those specializations.

The screen covered 301 saved comparisons in 58 series, including 172
nonzero exits, plus historical Foundation sources and drafts. No
equivalent combined claim was found. No private cross-module proof,
B53, B56, B58 or other stopped premise is used.

## Saved comparison

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Fixed comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| B55 source | `2604f3a82de1bdbb92ae1a2c16a54ccbfad4f7f0df72a83e119fa869df5cd7ce` |
| B59 statement | `dcee7550c2b982e2295a84cec495196665bf1ee9115042a4e189945eb772650d` |
| B59 source | `bb05980110bb52b2cc15a7015459dc4c69e741afe66cfccf8fb1eb6172fadeaa` |

Locked, offline metadata and verification ran in separate fresh
directories. Both exited 0 with empty stderr and seven unchanged inputs.
Verification returned aggregate success under the fixed six-atom limit.
There is no per-step atom trace. No replay, installation, shared change,
Kernel, TCB, pin, admission or coverage change.

For carrier sizes 0 through 4, enumeration checked 499 partial injections,
6,159 restrictions and 87,889 subset pairs. Of these pairs, 19,369
satisfied the two domain bounds. Dropping the bounds gave 17,570 failures
of reflection. An independent rank count agreed with all totals.
These finite checks supplement the proof.
