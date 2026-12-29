# One-based indices inside a supplied successor

[OneBasedIndex](src/one_based_index.miz#L72-L85) assumes
[ordinal_successor(n,m)](src/ordinals.miz). It constructs the unique set
G consisting of the pairs (i,j) with i ∈ n, j ∈ m and ordinal_successor(i,j).
Its exact domain is n and it [enumerates](src/finite.miz) its range
**m ∖ {∅}**. The range consists of the nonempty members of n together
with n itself when n is nonempty. At zero G is empty. At n = {∅},
its only row is (∅,n).

* [Inheritance](src/one_based_index.miz#L140-L196) gives naturality of
  every member of m. Each subset tested for extrema is also a subset of m.
* [Forward lookup](src/one_based_index.miz#L330-L459) takes the least j
  in the subset of m containing precisely the sets that contain i. This
  subset contains n. If i ∈ x ∈ j, then x belongs to the same subset,
  so j = x or j ∈ x. Either would force j ∈ j. Linearity therefore makes
  i the greatest member of j.
* [Reverse lookup](src/one_based_index.miz#L501-L549) takes the greatest
  member i of a nonempty j ∈ m. Since j = n or j ∈ n, we have i ∈ n.
  [Transitivity and maximality](src/one_based_index.miz#L199-L277)
  give j = i ∪ {i}. [OrdinalEndpoints](src/ordinal_endpoints.miz)
  gives uniqueness forward. Two different greatest members would belong
  to each other, proving [cancellation](src/one_based_index.miz#L686-L757).

Both private cuts use [bounded separation](interface.json#L19), on m
and on n × m. The [all-object law](src/one_based_index.miz#L283-L293)
excludes junk and determines G by extensionality even for a competitor
without an assumed bound.

The [prefix theorem](prefix_listing.md) keeps the original ordinal keys.
This result changes keys for a fixed length. It leaves construction of a
successor for arbitrary n and identification with MML natural numbers
and FINSEQ_1's Seg open. It uses no listing, representative selection,
renumbering of arbitrary subsets or matching of two enumerations.
All prior holds and stops stand.

## Local comparison

Base parent `43c19c74695a0263c0ce01f1dd35e9c410684a7e`. One isolated
[locked offline comparison](finite_image_listing.md#scope-and-evidence)
on CPU 6 with six unchanged imports passed on the first attempt.
The statement and input hashes matched, exit was 0 and stderr was empty.
Wall time was 1.41 seconds and peak RSS was 47,388 KiB. Admission and
dependency pins are unchanged.

A separate finite check compared the cut with both lookup constructions
at lengths 0 through 20. At lengths 0 through 3, exactly one graph per
length met the membership test among 16,660 candidates in total, allowing
an extra nonpair and an out-of-bounds pair.
