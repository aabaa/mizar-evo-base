# Reversing a finite listing

[ListingInverse](src/listing_inverse.miz#L66-L74) takes one
[finite listing](src/finite.miz) R of A at n. It constructs one graph I
with set rows, exact domain A and range n. For every object p,

    p ∈ I  ⇔  ∃ i,x ((i,x) ∈ R ∧ p = (x,i)).

Every occurrence survives. The theorem gives the pair test at arbitrary
objects and proves both criteria for that same graph.

* I is single-valued iff R enumerates A at n.
* I enumerates n at A iff A is a natural ordinal and R enumerates A at n.

For example, reversing [1,0,1] sends 1 to both 0 and 2. Reversing [1,0]
enumerates the two indices. Reversing [2] gives a function on {2}, but
{2} cannot serve as a natural length. The empty listing reverses to the
empty enumeration.

## Proof and ownership

The exact domain of R supplies the first-coordinate bound for
[BoundedInverse](src/bounded_inverse.miz#L34-L41). Its all-object law
excludes junk. Its product bound and the set members of A and n give
set coordinates for every row. Applying the pair test in both directions
exchanges the projections.

The main step [lifts cancellation](src/listing_inverse.miz#L321-L415)
from set indices and a set value to all object reads. Both indices
belong to n and the common value belongs to A. Substitute their set
representatives and apply EnumeratesDef. Conversely, functionality of I
identifies the indices of any common value. Functionality of R makes
distinct values in I unable to share an index. Thus once I is functional,
only naturality of its domain remains for the reverse enumeration.

The [#22 owner](https://github.com/aabaa/mizar-evo-base/pull/22) is included
unchanged from `7ac2f1efe5be6ce1f883e50004ff6496d9ac822a`, with its
original private cut and proof. Its four imports match Base #53.
The new proof needs no supplied inverse or second listing. Unlike
[the image construction](composed_image_listing.md), values become keys.
Even non-isolated edges are required, unlike #35's IsolatedEdgeInverse.
Neither #40's identity nor the [stopped index correspondence](enumeration_index_match.md)
is used. This concerns a relation between finite carriers. It gives
no listing of the set of ordered pairs, choice of one index among
repeats, length equality or correspondence with Formal.

## Local comparison

Parent `28580ab62315bc42a1ef053f23a96e8b51874e87`. Each locked offline
[comparison](finite_image_listing.md#scope-and-evidence) used CPU 5,
the same comparator and limits, and ListingInverse as the sole entry
with its eight imports including transitive dependencies. The imported
proofs were checked in that closure. No standalone replay or full run.

| Attempt | Result | Exit | Wall seconds | Peak KiB |
| --- | --- | ---: | ---: | ---: |
| Initial | kernel.theorem.unproved | 1 | 1.45 | 45,808 |
| Correction | success | 0 | 1.47 | 47,380 |

The diagnostic gave no proof location. The correction packaged the
quantified premises before applying implications and established each
pair of exchanged reads before invoking functionality. Both statements
matched the frozen bytes. Input and binary hashes held across each run
and both stderr streams were empty. Existing stops and holds stand.
No declaration admission, pin change or release claim follows.

SHA-256 including the final LF

```text
6931cb580fab4282d17619e2b790650a61ec4441268db94436087d1fe9383a5a  bounded_inverse.miz
e84cd055a24b3c7dc3aa0bd8e951bb41de3760c2e0cbaa8780feae3a13ff44a1  ListingInverse statement
bd053bcb28050ee40b4064664a54e985192f140d0bca5e8cf97db61d7741b699  listing_inverse.miz
```
