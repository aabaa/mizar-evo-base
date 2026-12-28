# Mapping a finite listing

[FiniteImageListing](src/finite_image_listing.miz#L43-L53) proves that
**S lists the image of A at the original length n**. In particular the
image is finite. If R enumerates A and F is injective on A, S enumerates
the image at n.

Use the [#49 definitions](finite_packet.md). Write R(i,x) for membership
of the ordered pair in R, and similarly for F and S. Supply all three
graphs.

* R lists A at n. Repetitions are allowed.
* F has set rows, exact domain A and is single-valued on all object reads.
  Thus its [range](src/relations.miz#L27-L31) is precisely F[A]. A map
  with additional keys would first need an exact restriction to A.
* S has set rows and exact domain n. For all **objects** i and y,
  S(i,y) holds iff some **set** x in A satisfies R(i,x) and F(x,y).
  Set rows exclude nonpairs, which the edge test alone cannot detect.

## Proof

At one index the two R reads [must agree](src/finite_image_listing.miz#L75-L139).
The F reads then agree, proving single-valuedness of S. Every S output
comes from F. Conversely, for any F(u,y), its domain places u in A.
[Splitting that row](src/finite_image_listing.miz#L142-L212) recovers
set representatives for both coordinates. This gives set members of the
image and a set input x equal to u. Coverage by R supplies an index for
that very x. The [path at that index](src/finite_image_listing.miz#L216-L296)
puts y in the range of S. Hence the ranges coincide on all objects.
The graph S and length n [witness finiteness](src/finite_image_listing.miz#L311-L324).
If a client supplies B with B = graph_range(S), substitution gives
the same listing and finiteness for B. A bound on the range alone
would allow extra elements.

For [enumeration](src/finite_image_listing.miz#L327-L403), start with
two indices in n reading the same set y. Injectivity of F identifies
the two middle values in A. Enumeration by R identifies their indices.
Both conditions matter. With distinct a and b, identifying them under
F turns [a,b] into a repeated listing. Even the identity preserves the
repeat in [a,a]. At zero, both ranges are empty.

## Scope and evidence

[#50](filtered_listing.md) at `4439fe2b73188afe7c43ef3b69ba2c57081afff8`
keeps old rows on a natural subdomain. Here the values can all change
and the domain stays fixed. [CompositeImage and CompositePathUniqueness](composite_paths.md)
test reachability and uniqueness of paths. The cancellation step here
shares the argument for one direction of general injectivity preservation.
Its conclusion concerns the guarded indices of an enumeration. No
separate composition, injectivity or surjectivity comparison was made.
The [image and preimage](image_preimage.md) and [adjunction](image_preimage_adjunction.md)
laws concern subsets and their witnesses without a listing.

No construction of S, removal of repeats, choice of length or cardinal
uniqueness follows. The [overwrite and descent stops](finite_packet.md#evidence-and-stops),
[packing and length handoff](finite_enumeration.md) and Formal ordinal
correspondence stop remain untouched.

One isolated 2026 comparison used the [#49 comparator](finite_packet.md#evidence-and-stops)
and the five unchanged source modules imported here. The frozen statement
matched before the run. Source and comparator hashes matched before and
after. Locked offline `cargo-mizar mizar check --package base --locked --offline --message-format json`
on CPU 4, limited to 55 CPU seconds, 59 wall seconds and 500 MiB address
space, passed on the first attempt. Exit 0, one JSON success record,
empty stderr, 0.99 wall seconds and 38,188 KiB peak RSS. This is local
comparison evidence only. Admission and release status are unchanged.

SHA-256 of the statement (lines 43–53 including the final LF) and file

```text
910b9a7fdd7649c058f2db0d6a00121edc97a043c22a6ff9a01d379c24ccdb43  statement
7819e2ab8dc4c2d725b25b1fca630c25a88fd0c20c735ef796bfd737b655f847  finite_image_listing.miz
```
