# Matching indices of two enumerations

[EnumerationIndexMatch](src/enumeration_index_match.miz#L35-L43) passed
local comparison on [Base #51](https://github.com/aabaa/mizar-evo-base/pull/51).
The separate theorem constructing a graph of the matches **stopped**.

Write R(i,x) for membership of the ordered pair in R. Suppose
`enumerates(R,A,n)` and `enumerates(S,A,m)` in [Base](src/finite.miz).
Define the common read test by

    M(i,j)  ⇔  ∃ set x ∈ A   R(i,x) ∧ S(j,x).

For every object i in n there is exactly one object j in m with M(i,j).
Instantiating the same result with S and R exchanged
gives existence and uniqueness in the other direction, since the same x
witnesses the reversed test.

## Checked argument

* [Existence](src/enumeration_index_match.miz#L69-L157) uses the exact domain
  of R to obtain a read. Its value belongs to A by range equality and has
  a set representative because A has set members. The exact range of S
  supplies a read of that representative. Its key belongs to m by the
  domain law. Mere inclusion of both ranges in A would allow missing values.
* [Cancellation](src/enumeration_index_match.miz#L160-L211) uses naturality
  of m to recover set representatives of both object keys in m. This is
  where the set-index hypothesis of `EnumeratesDef` applies.
* [Uniqueness](src/enumeration_index_match.miz#L214-L273) first uses
  single-valuedness of R at i to identify the two candidate values. Now
  cancellation in S identifies the two keys. A listing [a,a] in place of
  S would give two matches to the sole index of [a].

## Bounded graph argument and STOP

The following is a mathematical consequence. The graph theorem did not
pass comparison. Supply a set B with `cartesian_product(n,m) c= B`.
For each object p in B retain p precisely when it is a pair (i,j) of
set indices with i in n, j in m and M(i,j). This is the
[bounded separation argument](interface.json#L19) with the partial identity
on B. Any two outputs on p equal p. Replacement therefore gives a set H
contained in B, even if B is empty.

Every retained object is a set row. For arbitrary object arguments u,v,
pair injectivity identifies them with the retained coordinates in the
forward direction. Conversely, membership in the natural ordinals gives
set representatives of u and v. The product bound supplies their pair
in B, so the test retains it whenever they match. Thus

    H(u,v)  ⇔  u ∈ n ∧ v ∈ m ∧ M(u,v).

The guards exclude all outside keys and values. Existence in the two
orientations gives every key in n and every value in m. Hence
`graph_domain(H,n)` and `graph_range(H) = m`. Uniqueness in the first
orientation gives `single_valued(H)`. Uniqueness in the other makes H
injective. This proves bijectivity, including the empty case. The
all-object retention test determines H by extensionality.

Since n is natural and m has set members, these properties give
`enumerates(H,m,n)`. H would also witness a finite listing of m, hence
`cardinal_witness(m,n)`. The remaining length question requires a separate
rigidity result for natural ordinals. The match need not preserve order.
For distinct a,b the enumerations [a,b] and [b,a] exchange the two indices.

## Scope and comparison record

[Base #21](https://github.com/aabaa/mizar-evo-base/pull/21) and
[#22](https://github.com/aabaa/mizar-evo-base/pull/22) explain H as R
followed by the converse of S. Those constructors are absent from the
#51 tree. The proposed cut uses their bounded identity filter directly.
Neither [#36's general composition goals](composite_paths.md) nor
[#51's supplied output](finite_image_listing.md) provides this index law.
[Formal #174 and #175](finite_enumeration.md) handle length and size by
other arguments. No Formal dependency, overwrite, descent, packing,
cardinal uniqueness or admission is used.

Parent `37783409126408abb00c0654e9e733c8c4c12c37`. Each isolated closure
used the [#51 comparator and limits](finite_image_listing.md#scope-and-evidence)
and the same five unchanged declaration modules. The graph closures also
imported the passing match module byte for byte. Each invocation used
`cargo-mizar mizar check --package base --locked --offline --message-format json`.
All stderr streams were empty. Each failure reported
`kernel.theorem.unproved` without a step location.

| Target | Attempt | Exit | Wall s | Peak KiB |
| --- | --- | ---: | ---: | ---: |
| EnumerationIndexMatch | initial | 1 | 0.83 | 35,708 |
| EnumerationIndexMatch | correction | 0 | 0.89 | 35,652 |
| EnumerationIndexCorrespondence | initial | 1 | 1.43 | 48,108 |
| EnumerationIndexCorrespondence | correction, STOP | 1 | 1.47 | 49,192 |

The match correction grouped the domain test and specialized cancellation
at all three arguments. The graph correction separated pair witnesses,
value symmetry and range inclusion. Its diagnostic repeated byte for byte.
Both statements stayed fixed. Only the passing source is packaged.

SHA-256 of the statements, including the final LF before `proof`

```text
f3a0f3b02a6e9d71f1f0f9cc13307ef73d3d6bcb1cf08abd52cf55e1faa9cf36  EnumerationIndexMatch
636e61aa409439408fdb6185e9742424167ee7cc18ba0dc3f8b8cdff58830aec  EnumerationIndexCorrespondence
```
