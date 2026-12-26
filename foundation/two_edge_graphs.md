# Two entries in a graph

Let G = {(a,b), (c,d)} for arbitrary objects a, b, c, d. Both results
use the ordered and unordered pairs of [base.relations](src/relations.miz).
They allow coincident entries.

- [TwoEdgeProjections](src/two_edge_projections.miz) gives a concrete
  domain witness. An object x belongs to {a,c} iff some (x,y) belongs to G.
  It also proves `graph_range(G)` = {b,d}. Each key carries its own value.
  Each value has its own source key. The reverse bounds follow by decoding
  an edge. [SetExtensionality](src/extensionality.miz) identifies the range.
- [TwoEdgeFunctionality](src/two_edge_functionality.miz) proves that any
  two edges of G at the same key have equal values iff a = c implies b = d.
  For necessity, use a as the common key when a = c. For sufficiency,
  two reads of the same entry agree immediately. Reads of different
  entries at a common key force a = c, so compatibility gives b = d.

Thus distinct keys may share a value. Repeating the same entry is harmless.
Two different values for the same key violate single-valuedness even though
the projection formulas still hold. The private predicate in the second
proof abbreviates the universal condition displayed in full in the theorem.
Neither proof needs a finite-map type, a lookup convention or a domain
constructor.

## Correspondence and scope

Original native proofs against Base `966bd357269e7e20ad62211fa444f634ef034749`.
Source locations follow Mizar 8.1.15 / MML 5.106.1517, archive SHA-256
`2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`.

| Member | Lines | SHA-256 of member |
| --- | --- | --- |
| `relat_1.miz` | 280–317 | `bb589ca43c0846d48e7184960168b4fad73863f3eed2c599eaca682144a4c951` |
| `xtuple_0.miz` | 354–356, 384–386 | `cb82ec1330d39c29b6441266771b0bbb92c20e5c213341e608c7c7f5b4fc5b5a` |
| `funct_1.miz` | 34–36 | `9a61e41d3f4b33e56a1f0195448bb9826f75552e0289cc2dee79dc766150c222` |

RELAT_1:T10 has two projection equalities. Base expresses the first through
the full XTUPLE_0:D12 membership test and the second through the existing
D13 range term. RELAT_1 uses a Relation-like registration at lines 187–192
and typed synonyms at 216 and 223. Those steps remain outside this result.
The single-valuedness criterion is an original consequence of the test in
FUNCT_1:D1. No attribute or registration is introduced.

Each module passed a separate locked, offline package comparison with
development processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
The comparisons rely on the existing constructor handling, including
Kuratowski pair injectivity. Constructor admission, individual certification,
independent audit and official validation remain open. No article or item
credit is claimed.
