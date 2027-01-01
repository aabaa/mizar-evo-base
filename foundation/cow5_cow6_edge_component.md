# COW5–6 · The rectangle through an edge is its component

[EdgeComponent](src/edge_component.miz#L56) passed one isolated
comparison. The new claim identifies the **greatest rectangle through
a given edge** by an independent test for connectivity. The overlapping
row criterion and its transpose were excluded as prior work.

Write $xRy$ for `ordered_pair(x,y) in R`. Only pair membership matters.
For $R\subseteq A\times B$ these tests cover the entire relation.
Inputs and outputs are separate copies even if $A$ and $B$ overlap.
Assume [three-edge completion](src/edge_component.miz#L7)

$$
xRy\land zRy\land zRw\quad\Longrightarrow\quad xRw.
$$

There is no uniqueness assumption Q, totality or distinctness requirement.

## COW5 · From overlapping rows to a local rectangle

Two rows that share $y$ agree at every $w$. Completion transfers $zRw$
to $xRw$, and swapping $x,z$ transfers it back. Conversely, equality
whenever rows share an output gives the fourth edge immediately.
For columns sharing $z$, transfer $xRy$ to $xRw$ by the same rule
and exchange $y,w$ for the reverse. Column equality on overlap also
implies completion. Empty rows or columns need no witness. These are
B76's row criterion and its dual, with no separate comparison.

Fix $aRb$. Use the two predicates $I_b(x)\iff xRb$ and
$O_a(y)\iff aRy$. Their conjunction describes the local rectangle.

* [Feasibility](src/edge_component.miz#L81) follows from $xRb,aRb,aRy$.
  The anchor itself satisfies both tests.
* [Greatestness](src/edge_component.miz#L94) holds among all supplied
  rectangular subrelations $T\subseteq R$ containing $aTb$. Each $xTy$
  forces $xTb$ and $aTy$ by fullness of $T$. Inclusion transfers both
  to $R$. For any competing sides through $a,b$, pairing each input
  with $b$ and each output with $a$ gives the same bounds pointwise.

Thus every rectangle through the anchor lies inside this one, which
makes it uniquely maximal there. No row, column, product or family is
constructed. For a set with nonpair members the comparison concerns
only its edges.

## COW6 · An independent component test

For [any set $S$ and objects $p,q$](src/edge_component.miz#L21), mark
input $x$ by $xSq$ and output $y$ by $pSy$. A marking is consistent
if these truth values agree along every $R$-edge. For edges $aRb,cRd$,
[same_component](src/edge_component.miz#L34) requires every consistent
marking to agree at $a,c$ and at $b,d$. Its definition never asks for
a cross edge of $R$.

The [key invariant](src/edge_component.miz#L139) says that **on every
edge** $xRy$,

$$
xRb\quad\Longleftrightarrow\quad aRy.
$$

Indeed $aRb,xRb,xRy$ give $aRy$, and $xRy,aRy,aRb$ give $xRb$.
So $S=R,p=a,q=b$ already supplies a consistent marking. This proves

$$
(a,b)\text{ and }(c,d)\text{ share a component}
\quad\Longleftrightarrow\quad aRd
\quad\Longleftrightarrow\quad cRb.
$$

[Without $aRd$](src/edge_component.miz#L180) the displayed marking
separates the edges since the anchor is marked. [With $aRd$](src/edge_component.miz#L199)
every consistent marking agrees along the path $b,a,d,c$.
This also justifies the ordinary bipartite path interpretation. Every
finite walk preserves consistent marks step by step, and agreement
forces the explicit path above. The source verifies the marking test.
The walk argument needs no formal path datatype or reachability set.

For joined edges, [the witnesses $a,b$](src/edge_component.miz#L245)
give a common input and a common output. For [separate edges](src/edge_component.miz#L256),
a common input $u$ would give $aRd$ by the invariant on $uRd$.
A common output $v$ would give $cRb$ by the invariant on $cRv$.
Hence the **whole input sides** are disjoint, as are the **whole output
sides**. In the joined case the overlapping row and column tests give
identical sides. With no supplied edge the theorem is vacuous.

For example, take the four edges on inputs $1,2$ and outputs $p,q$,
plus just $3Rr$ on a third input and output. Completion holds, Q fails,
and the first four edges form one component separate from $3Rr$.
The whole graph misses $1Rr$. Conversely, with just $1Rp,2Rp,2Rq$,
Q holds and the edges are connected, yet $1Rq$ is absent. The local
product at $2Rp$ has a hole. Completion is essential.

## Prior results and exclusions

| Prior material | Boundary |
| --- | --- |
| B76, B79, B80, B81 | B76 already compares overlapping rows and proves transitivity on occupied inputs. B79 expresses the three-edge rule by composition. B80 tests cuts. B81 assumes disjoint supports for a union. Here the invariant identifies a whole component from one edge and proves separation. |
| Y07 and Y08 | The hull and recovery tests need all cross edges to recover $R$ as one product. Only the competitor $T$ must be full here. The extra $3Rr$ above rules out whole-relation recovery. |
| N3, COW1–3 | The distinct-input square exclusion Q bounds common outputs. Neither implication between Q and completion holds, as the examples show. No square, clique or transitivity comparison was repeated. |
| N7 STOP and N8 | N7 compares supplied maximal pairs under extension, and N8 studies common-attribute closure. The local predicates here are forced by an edge and also separate components. No maximal-pair existence or stopped proof is used. |
| JX01–04, JX05–07, JX11–12, JX15–16 | A cut can retain holes. Observation and fiber tests concern images or witnesses. Invariance under given involutions specializes equivalence saturation. None gives this two-sided marking criterion from three-edge completion. OBS1–3 and prior STOPs stayed closed. |
| MML 5.106.1517 | RELAT_2 T30 concerns orientation coverage on a single field and T31 concerns transitivity. EQREL_1 T62 compares unions from a partition. These do not identify bipartite components by one cross edge. |

The local screen covered 837 saved statement records under 659 names,
including stopped drafts, plus 179 legacy extracts. The MML checkout
was `0e64f826e2dcbb65e77d1e387c0e2f1c4431e46e`. The 545 selected
first-100 theorem index rows give constructor metadata only. The
search is partial. This is an original Base draft with no global
priority, MML credit or formal admission claimed.

## Comparison record

Six unchanged Base files (workspace manifest and lockfile, Foundation
manifest, `lib.rs`, [relations](src/relations.miz) and [subset](src/subset.miz))
plus the new root formed the seven inputs. Static review counted 39
justifications, 14 universal instances and 25 Boolean steps, each
within six atoms. The only witnesses are the supplied objects $a,b$.

One `mizar verify --locked --offline --message-format json` returned
exit 0, JSON success and empty stderr. All seven digests and the
executable digest matched before and after. No replay, unmerged proof
dependency, added import, axiom, Kernel, TCB or pin change.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Module | `5e30eda61896073820aaee36392f3b1a49250b4167849d046083880e5d0703e4` |
| Raw stdout | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

A separate exhaustive check compared both overlap criteria with
completion for 74,963 relations with each carrier size from 0 to 4.
Of the 3,499 closed relations, 935 violated Q and 2,798 lacked global
fullness. Graph traversal, consistent markings and the local tests
agreed for 14,188 anchors and 67,672 ordered edge pairs, including
24,772 separated pairs. All 54,703 comparisons with nonempty
rectangles through an anchor passed.
