# Taking a prefix of a finite listing

[PrefixListing](src/prefix_listing.miz#L23-L33) takes a listing R of A
at n and a natural ordinal m ⊆ n. It constructs
**S = R ∩ (m × graph_range(R))**. For all objects i and x,

    (i,x) ∈ S  ⇔  i ∈ m and (i,x) ∈ R.

Every original row witnesses its own value bound. Each i in m belongs
to n, so the [domain law](src/graphs.miz) supplies a read there. The
product excludes every other key. At m = ∅ it excludes every member
of S, so both S and its range are empty.

With S ⊆ R and exact domain m proved, [SubgraphListing](src/subgraph_listing.miz)
gives a listing of graph_range(S) at m, finiteness of that range and
enumeration when R enumerates A. For example, cutting [a,a,b] at one
keeps only the first a. No value test in [FilteredListing](filtered_listing.md)
can keep one occurrence of a and discard the other.

The restriction term also occurs in Formal's PlanSequencePrefix, which
preserves sequence reads. This Base theorem closes the listing and
enumeration argument using only the [fixed Base definitions](finite_packet.md).
It neither renumbers arbitrary subsets nor asserts finiteness of the set
of ordered pairs. All prior holds and stops remain in effect.

## Local comparison

Base parent `46abf5ec8049672c163994e8aeca9092936fb837`. The
[locked offline comparator and limits](finite_image_listing.md#scope-and-evidence)
on CPU 6 checked the new entry with its six unchanged imports. Both
attempts used identical statement bytes and had empty stderr.

| Proof | Result | Exit | Wall seconds | Peak KiB |
| --- | --- | ---: | ---: | ---: |
| Initial | kernel.theorem.unproved | 1 | 1.15 | 38,896 |
| Direct empty-range proof | success | 0 | 1.21 | 39,120 |

The diagnostic supplied no location. The correction proves emptiness
of the actual range directly from the product and range membership laws.
A separate finite check matched restriction against sequence prefixes
for all 7,108 cuts of 1,093 listings over three values at lengths 0–6.
This comparison leaves admission and dependency pins unchanged.
