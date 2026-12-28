# Filtering a finite listing without renumbering

Use the [#49 definitions](finite_packet.md) at
`33e0a8861b3c7396f8d6f7f2a34caf293ecd6e47`. Let R list A at n.

* [SubgraphListing](src/subgraph_listing.miz) takes S ⊆ R with exact
  domain m, where m ⊆ n is natural. S lists its own range at m, so that
  range is finite. Rows and functionality descend to S. Each output
  occurs in A and therefore has a set witness. If R enumerates A, a
  repeated value in S would give the same two indices in R, so S also
  enumerates its range.
* [FilteredListing](src/filtered_listing.miz) takes any set B and a
  natural m ⊆ n. Require **every** row (i,x) of R to satisfy
  i ∈ m iff x ∈ B. Then **R ∩ (m × B) lists A ∩ B at m**. In particular
  A ∩ B is finite, and the construction preserves enumeration.

The second theorem supplies the graph by [intersection and product](src/relations.miz).
Each key in m already has a row in R. Its value passes the test, and
the product excludes other keys. Conversely, for x ∈ A ∩ B, the original
listing supplies an index for x. The test keeps that very index. These
two directions give the exact domain and range needed for the transfer.
All row tests quantify over objects. The four private predicates group
proof steps. There is no new public definition.

For a ≠ b, selecting {a} from [a,a,b] gives [a,a] at length 2.
Selecting {a} from [a,b,a] retains indices {0,2}, which cannot serve
as a natural length. Merely meeting each selected value in the prefix
would miss the last occurrence. The empty selection works at zero.
No arbitrary filtering, packing, choice of m or general cardinal result
follows here.

## Ownership and comparison

The Base #19–49 screen separates this result from the #20 constant
graph, #23 restriction, #31–35 projection and fiber laws, #36 composite
paths and #37–47 relational and family laws. Earlier
`ColumnRestrictionRange` at `b9b40e8` already handles the column image
identity. The new conclusions concern exact natural indices, listing
and preservation of enumeration. The [image and intersection stop](image_preimage.md)
and [composition stops](composite_paths.md) remain closed.

In Formal at [c3ec0ce](https://github.com/aabaa/mizar-evo-formal/tree/c3ec0ce0ad5b23d44bda64dc048e2e11891e3d1e),
`PlanSequencePrefix` preserves reads on a shorter domain. It does not
identify a filtered listing. `PlanFiniteSetOperations` asks for
unrestricted operations on two finite sets. The singleton, packing,
length and size results remain with Formal. No client import or change
to the [#48 handoff](finite_enumeration.md).

Isolated 2026 comparisons used the [#49 comparator](finite_packet.md#evidence-and-stops)
offline and locked on CPU 4 with limits of 55 CPU seconds, 59 wall
seconds and 500 MiB address space per run. The second closure imported
the passing first source. Statements were byte-identical across attempts.

| Target | Results in order | Passing wall seconds | Passing peak KiB |
| --- | --- | ---: | ---: |
| SubgraphListing | unproved, pass | 0.84 | 35,636 |
| FilteredListing | source refusal, unproved, pass | 1.19 | 40,852 |

The refusal was `subset.source.unsupported_or_inconsistent`.
Both unproved results were `kernel.theorem.unproved` on distinct targets.
All three exited 1, both passes exited 0, and all stderr streams were
empty. These are local comparison results only. Admission and release
status are unchanged.
