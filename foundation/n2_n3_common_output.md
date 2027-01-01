# N2 and N3 · Common outputs of two inputs

[CommonOutputWitnesses](src/common_output.miz#L81) passed its first and
only isolated comparison. It treats a supplied set $R$ by the edge test
$xRb$ meaning `ordered_pair(x,b) in R`. Only outputs in the supplied
carrier $B$ count. If $R\subseteq A\times B$, this covers every edge. No totality or functionality is assumed.

Write
$$
W(x,z,b) \iff b\in B\land xRb\land zRb,
\qquad
H(x,z) \iff \exists b\ W(x,z,b).
$$
These [predicates](src/common_output.miz#L5) require no set of rows,
converse, composite or graph for $H$.

## N2 · When two links imply a third

A [given common output](src/common_output.miz#L99) witnesses $H(x,z)$.
The same witness works in reverse. Also $H(x,x)$ holds exactly when
some $b\in B$ satisfies $xRb$. Thus $H$ is reflexive on the occupied
inputs. An empty row has no links, even to itself.

For fixed $x,m,z$, the [transitivity implication](src/common_output.miz#L127)
$H(x,m)\land H(m,z)\Rightarrow H(x,z)$ is equivalent to

$$
\forall b,d\quad W(x,m,b)\land W(m,z,d)\land b\ne d
\ \Rightarrow\ \exists e\ W(x,z,e).
$$

The implication gives the test by using $b,d$ for the two links.
Conversely, open the two witnesses. If they agree, the outside edges
already have the same output. If they differ, use the test. Quantifying
over triples gives the global criterion. [At most one output at
$m$](src/common_output.miz#L223) suffices since the different-witness
case cannot arise. The links themselves ensure that this row is occupied.

For example, take three inputs and distinct outputs $p,q,r$ with exactly
the following edges.

| Input | $p$ | $q$ | $r$ |
| --- | --- | --- | --- |
| $x$ | yes | | yes |
| $m$ | yes | yes | |
| $z$ | | yes | yes |

Every two inputs share an output, but the links through $m$ use $p,q$
and the only endpoint witness is $r$. This violates rectangle completion
since $xRp,mRp,mRq$ hold and $xRq$ fails. Delete $zRr$ and the links
through $m$ persist while transitivity fails. Both examples satisfy N3's
four-edge exclusion.

## N3 · A fixed pair of distinct inputs

Fix $x\ne z$. The [forbidden configuration](src/common_output.miz#L54)
is a pair $b\ne d$ in $B$ with all four edges
$$
xRb,\qquad zRb,\qquad xRd,\qquad zRd.
$$
It is absent iff at most one output satisfies $W(x,z,\cdot)$.
In [witness form](src/common_output.miz#L273), given $W(x,z,b)$, every
$d$ satisfies $W(x,z,d)\iff b=d$. A different witness gives exactly the
four edges, and equality reuses the given witness. With no witness the
condition holds vacuously. Quantifying over distinct input pairs excludes
every such square. Allowing repeated inputs would also forbid two outputs
in a single row.

**If a set $C$ is supplied** with $b\in C\iff W(x,z,b)$ for every object,
the [greatest-factor law](src/common_output.miz#L332) is
$$
Y\subseteq C \iff \forall b\in Y\quad b\in B\land xRb\land zRb.
$$
Indeed each direction substitutes the membership test at the same $b$.
Taking $Y=C$ gives feasibility, and every feasible $Y$ is included.
The same test at $b,d$ gives [both directions](src/common_output.miz#L377)
of the equivalence between at most one member of $C$ and absence of
the square. Nothing asserts existence of $C$ or of an output.

## Prior results and scope

The local screen covered 829 statement records under 651 names, including
stopped drafts. Legacy coverage was partial. The following comparisons
explain the selection of one combined statement. No earlier proof was used.

| Earlier work | Overlap and distinction |
| --- | --- |
| B74, B76, B79 | B74 compares whole rows. B76 already gives the occupied diagonal and symmetry, and transitivity under rectangle completion. B79 characterizes that completion law. The three-row example separates the exact N2 condition from it. |
| B27 STOP, B83, JX05–07, JX11–12 | Map kernels and separation of fibers include common-witness tests. Forbidding every common output of distinct inputs is stronger than N3. JX05 varies completions of observations. The example above permits one shared output per pair and several outputs per row. |
| B125 STOP, B127 notes, N7 STOP | The factor law specializes the common-attribute argument to two inputs. It received no separate comparison. N3 fixes the inputs and tests two different output witnesses. It neither maximizes both sides nor constructs common sets. |
| JX01–04, Y07, Y23–24 | A rectangular cut can have holes. The hull and cross-edge criteria allow complete squares. A full two-by-two rectangle satisfies completion and violates N3. |
| N1, N9 STOP | Uniform rows and uniqueness of the endpoint of a two-step path are different tests. Here the two links can use different witnesses and only the middle row needs to be single-valued for the sufficient condition. |

## Comparison record

Preflight matched the saved processor executable, checker and kernel
source identities and six unchanged Base support files. The isolated
package had one root, `common_output.miz`, with exactly two leaves,
[relations](src/relations.miz) and [subset](src/subset.miz). The latter
supplies the factor inclusion test. This excludes the disconnected
`subset.miz` layout in B140, Y03 and N9. The explicit proof introduces
the supplied witness with `take b`. The six-atom review of the 65
justifications was static.

One `mizar verify --locked --offline --message-format json` invocation
returned exit 0, JSON success and empty stderr. All seven input digests
and the executable digest stayed unchanged. No replay, new dependency,
axiom, kernel, trust or pin change. Independent review and formal
admission remain pending.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Module | `e411626807e6d7cec8250dde49bf171408bd0a330f80a9c046ddb37a56f7f559` |
| Raw stdout | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

A separate finite check covered 689 relations on carrier sizes 0–3,
16,490 input triples, 1,840 distinct unordered input pairs and 27,384
factor comparisons including an outside object. All checks passed.
All four combinations of transitivity and square exclusion occurred.
