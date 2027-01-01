# COW1 and COW2 · Common outputs of cliques

[CommonOutputCliques](src/output_cliques.miz#L128) gives a local test for
when pairwise sharing extends to a single output for a whole clique.
The first isolated comparison passed. This is an original Base draft
pending independent review and formal admission.

Write $xRb$ for `ordered_pair(x,b) in R`. For supplied sets $R,A,B$ use

$$
W(x,y,b) \iff b\in B\land xRb\land yRb,
\qquad H(x,y) \iff \exists b\ W(x,y,b).
$$

[Hypothesis Q](src/output_cliques.miz#L40) says that for distinct
$x,y\in A$, any two witnesses for $H(x,y)$ agree. A pair may have
no witness, and one row may have many outputs. Only edges from $A$
into $B$ matter. The two carriers may overlap. No set representing
$H$ is needed.

## COW1 · What can happen on a triangle?

Fix distinct $x,y,z\in A$ with all three links. Take arbitrary witnesses
$W(x,y,b)$, $W(y,z,c)$ and $W(x,z,d)$. There are exactly two cases.

| Witnesses | Common output of all three | Alternating six edges on these inputs |
| --- | --- | --- |
| $b=c=d$ | Yes, uniquely $b$ | Absent |
| $b,c,d$ pairwise distinct | None | Present |

[If two witnesses agree](src/output_cliques.miz#L225), their edges
already cover all three inputs. Conversely, a common output $t$ witnesses
each pair, so [three applications of Q](src/output_cliques.miz#L150)
give $b=t$, $c=t$ and $d=t$. This rules out exactly two equal witnesses.

The [six-edge test](src/output_cliques.miz#L80) asks whether there exist
pairwise distinct $b,c,d\in B$ with

$$
xRb,\quad yRb,\quad yRc,\quad zRc,\quad zRd,\quad xRd.
$$

Distinctness is required on each side separately. There are no missing-edge
requirements. [Opening the six edges](src/output_cliques.miz#L320)
gives witnesses in the second case. Conversely, if there is no common
output, [open the three links](src/output_cliques.miz#L354). Their
witnesses are necessarily distinct and give the six edges. Thus on a
sharing triangle, absence of a common output is equivalent to existence
of these six edges. Without pairwise sharing, three empty rows would
have neither a common output nor six edges.

## COW2 · One output for an arbitrary clique

Suppose the six edges are excluded for every triple of distinct inputs
in $A$. Let $C\subseteq A$ be supplied, with $H(u,v)$ for all distinct
$u,v\in C$. Fix two distinct members $x,y\in C$. Then

$$
\exists!\, b\in B\quad \forall z\in C\quad zRb.
$$

[Open the link at the fixed pair](src/output_cliques.miz#L452) once,
obtaining $b$. Its two edges handle $z=x$ and $z=y$. For any other
$z\in C$, the three inputs form a sharing triangle in $A$. Exclusion
and COW1 give a common output $t$. Since $t$ also witnesses the fixed
pair, Q gives $t=b$, hence $zRb$. [Any competing output](src/output_cliques.miz#L567)
agrees with $b$ on the same pair. The proof works for infinite cliques
and uses no choice function. The two anchors matter. A singleton with
an empty row or with two outputs is vacuously a clique.

## Prior results and selection

The screen covered 833 saved statement records under 655 names, including
stopped drafts. Legacy coverage is partial. Only the two related results
above entered the comparison, in one theorem.

* [Base #150 at 5f93988](https://github.com/aabaa/mizar-evo-base/blob/5f93988fa28d9a2892c944f4beccace233f8d0ac/foundation/n2_n3_common_output.md)
  already closes a two-link path when its witnesses coincide. N2 tests
  whether different witnesses still give **some** endpoint link and
  gives single-valuedness at the middle row as a sufficient condition.
  Here all three links are given. The new question is whether their
  witnesses must agree or form the obstruction.
* N3's square exclusion supplies precisely Q on distinct pairs. Q is
  assumed here. The supplied two-row factor law and its B125/B127
  specializations receive no separate credit. Neither Q nor that factor
  law asserts existence of an output for a clique.
* B76/B79 use rectangle completion to control overlap. B94 tests a
  shared intermediate for two exact factors. W14 compares columns.
  Common-attribute closure can preserve an empty collection of common
  outputs. None of these arguments supplies the output forced here by
  exclusion and the two anchors. No N8 or N10 dependency is used.

For the [example in #150](https://github.com/aabaa/mizar-evo-base/blob/5f93988fa28d9a2892c944f4beccace233f8d0ac/foundation/n2_n3_common_output.md#L39),
the rows $\{p,r\},\{p,q\},\{q,r\}$ have transitive sharing and satisfy
Q. They form a clique with no common output. The rows
$\{p,r\},\{p,q\},\{p\}$ give the same sharing relation and still
satisfy Q, but now $p$ covers the clique. Both examples violate
rectangle completion. Deleting the last row’s $r$ from the first example
removes the cycle and breaks transitivity. COW2 only needs links inside
the given clique.

Dropping Q also breaks the classification.
With rows $\{p,q\},\{p,q\},\{p\}$ the witnesses can be $q,p,p$,
and three full rows on $\{p,q,r\}$ allow both a common output and
six alternating edges.

## Comparison record

The isolated package contained exactly the workspace manifest, lockfile,
Foundation manifest, `lib.rs`, [relations](src/relations.miz),
[subset](src/subset.miz) and [output_cliques](src/output_cliques.miz).
The sole root uses ordered pairs and applies `SubsetDef` to $C\subseteq A$.
Preflight matched the six support files, executable and checker and
kernel source identities. All 91 justifications were within the static
six-atom bound.

One `mizar verify --locked --offline --message-format json` invocation
returned exit 0, JSON success and empty stderr. All seven inputs and
the executable retained their digests. No replay, new dependency,
axiom, Kernel, TCB or pin change. Prior STOP decisions remain closed.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Module | `9130b675985c84d67d561a6b932a41c7733132d135df9f5140b349b0c29d3a13` |
| Raw stdout | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

An exhaustive finite check enumerated 74,963 relations for input and
output sizes 0 through 4. Among the 23,327 satisfying Q, it tested
85,065 unordered input triples by direct six-edge search and row
intersection. The sharing triangles split into 10,593 equal and 2,694
distinct witness triples. Among 20,825 relations also excluding six
edges, it checked 160,190 ordered anchor pairs across cliques of sizes
2 through 4. All checks passed.
