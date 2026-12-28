# Constructing the image of a finite listing

[ComposedImageListing](src/composed_image_listing.miz#L100-L117) constructs
**one graph S** listing `graph_range(F)` at the original length n. Supply
a listing R of A at n, the bound R ⊆ n × A, and a graph F with set rows,
exact domain A and single-valued reads on objects. No output graph is
required. The result includes finiteness of the image. If R enumerates A
and F is injective on A, S enumerates the image.

## From a bounded relation to a listing

1. [Apply BoundedComposition](src/composed_image_listing.miz#L119-L147)
   with arguments **n, A, R, F**, in that order. The supplied bound is
   its premise. The result lies in n × graph_range(F). Writing R(i,x)
   for membership of the ordered pair, the test for every object p is

       p ∈ S  ⇔  ∃ i,y ((∃ x (R(i,x) ∧ F(x,y))) ∧ p = (i,y)).

   The theorem also gives the pair test and uniqueness among all sets
   satisfying the object law. The singleton guard S ∈ {S} keeps the same
   witness throughout the proof.
2. [Recover the middle set](src/composed_image_listing.miz#L162-L211).
   R(i,x) puts x in graph_range(R) = A. Since A has set members, a set
   equal to x witnesses both edges. Conversely a set in A witnessing the
   two edges already supplies an object path.
3. [Check the rows](src/composed_image_listing.miz#L213-L268). Naturality
   gives set members of n. Splitting a row of F and using pair injectivity
   supplies a set representative for each output. Thus the product bound
   gives set rows for S. An edge test alone would miss a stray nonpair.
4. [Prove exact domain](src/composed_image_listing.miz#L332-L431).
   Every i in n has an R read x. The exact domain of F supplies an output
   there. Conversely the product bound puts every S key in n.
5. [Apply FiniteImageListing](src/composed_image_listing.miz#L432-L492).
   The original graph S now meets all [#51 hypotheses](finite_image_listing.md).
   Range equality follows from the listing definition. The local B names
   graph_range(F) by equality and is discharged in the proof.

For example, a map identifying a and b sends [a,b] to a repeated listing.
At length zero the product is empty. Allowing F an extra key with a fresh
value would break range equality even though every listed input still
has an output.

## Ownership and evidence

The [Base reuse decision](https://github.com/aabaa/mizar-evo-base/issues/1#issuecomment-8103503589)
permits downstream comparison with original hypotheses and dependencies.
[Base #21](https://github.com/aabaa/mizar-evo-base/pull/21) reports a
passing comparison and independent archive checks at
`2b39c6a04ee95147f428658f637aad7dbd0ebdf4`. Its
[owner module](src/bounded_composition.miz) is included byte for byte.
The four imports relations, subset, membership_agreement and extensionality,
the interface and relation packets, manifests, lock and library root match
that object. The private predicates ViaDef, PathEntryDef and ExactPathsDef
and the private functor PathCutDef stay inside the owner. The cut uses the
[partial Replacement argument](interface.json#L19) inside an independent
grid. SetExtensionality gives uniqueness. Only the public theorem is cited.

The [#49 definitions](finite_packet.md) and [#51 source](src/finite_image_listing.miz)
match the archived #51 comparison. Parent
`62549199903b6e328f244bde11f750b0f867ec9d`. Both isolated checks used the
new consumer as sole entry with its nine imported modules. Imported proofs
were checked in that closure. No standalone reruns or full package check.
The [#51 comparator and limits](finite_image_listing.md#scope-and-evidence)
were unchanged. Both statements matched the same frozen bytes, all input
and binary hashes held, and stderr was empty.

| Attempt | Result | Exit | Wall seconds | Peak KiB |
| --- | --- | ---: | ---: | ---: |
| Initial | kernel.theorem.unproved | 1 | 2.05 | 54,612 |
| Correction | success | 0 | 2.12 | 55,860 |

The diagnostic gave no proof location. The correction kept the uniqueness
quantifier with the existential graph and named the target range during
witness transfer. A supplementary finite check compared grid selection
with pointwise mapping for all 1,765 listings of lengths 0 through 4 over
three values paired with maps from their exact ranges to those values.

SHA-256 including the final LF

```text
3a0bcfd7755783ab1cb0e581219d4b873ce1ea361a19990e296459d1fc0e7841  bounded_composition.miz
f8426f37a372a1f2806eaaf175419c5d800a2b96e9482162b4d387e836ae8894  ComposedImageListing statement
253651c4c3cbc7edbe77a2fb29ecab667db9f0688f19920b0045790c6069af32  composed_image_listing.miz
```

This is local comparison evidence only. The [general composition stops](composite_paths.md)
and [index correspondence stop](enumeration_index_match.md) stand.
[Prefix filtering](filtered_listing.md) still requires a natural subdomain.
#49 supplies no checked construction of a new length and increasing index
map for an arbitrary subset. No packing, length rigidity, Formal dependency,
pin change or declaration admission follows.
