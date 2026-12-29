# Selecting the first occurrence in a finite listing

[LeastOccurrenceSelection](src/least_occurrence_selection.miz#L79-L95)
requires a [finite listing](src/finite.miz) R of A at n and a supplied
set B with A × n ⊆ B. In particular A = graph_range(R). Write R(i,x)
for membership of the ordered pair. The result constructs a unique
graph S with the following law for **every object** p.

    p ∈ S  ⇔  ∃ x ∈ A, i ∈ n (
        R(i,x) and (∀ set j ∈ n, R(j,x) implies i = j or i ∈ j)
        and p = (x,i)).

S lies in B and in A × n, has set rows, exact domain A and a single
index per value. The pair criterion holds for arbitrary objects x,i.
For each S(x,i), [reading back](src/least_occurrence_selection.miz#L479-L502)
gives R(i,y) iff y = x for every object y. Thus R after S is the identity
on A. For distinct a,b the listing [a,a,b,a] selects a ↦ 0 and b ↦ 2.
Reading the value at index 3 and selecting its index returns 0. At zero,
A and S are empty even if B contains unrelated objects.

## Construction

Both private cuts use [bounded separation](interface.json#L19). The
partial identity retains its input exactly when the test holds. Its
outputs on a common input coincide, and neither test mentions its result.

* [Separate the occurrences](src/least_occurrence_selection.miz#L219-L317)
  of x inside n. For x in A, range equality gives an R read and the
  domain law places its index in n. This inhabited subset has a least
  set member by [NaturalOrdinalDef](src/ordinals.miz). No choice of a
  family of witnesses is needed.
* [Separate the graph](src/least_occurrence_selection.miz#L119-L218)
  inside B. Every qualifying pair is in A × n, so the bound loses none.
  Pair injectivity gives the pair test. Both carriers have set members.
  The all-object law excludes nonpairs and [determines S](src/least_occurrence_selection.miz#L503-L533)
  by extensionality, even against a competitor with no assumed bound.
* [Compare two selected indices](src/least_occurrence_selection.miz#L354-L478)
  using their set representatives in n. If distinct, each belongs to
  the other. Transitivity then gives self-membership, contradicting
  irreflexivity. Single-valuedness of R gives the read-back law.

[Reversal](listing_inverse.md) keeps every occurrence. The
[transversal criterion](transversal_lift.md) tests a supplied subset.
Here the selected indices can have gaps. There is no renumbering,
factor map construction, fresh append, finiteness claim for a set of
ordered pairs, or transfer to Formal. Existing holds and stops stand.

## Local comparison

Base parent `bb6206bfa955ea20f57e853e02526c8fe301b2e0`. One locked offline
[comparison](finite_image_listing.md#scope-and-evidence) on CPU 6 used the
new entry and its seven imports. No dependency on ListingInverse. The
frozen statement matched, input and binary hashes held, and the first
attempt passed with exit 0, empty stderr, 1.23 wall seconds and 43,324 KiB
peak RSS. No standalone replay, full check, admission or pin change.

A separate finite check compared selection with first positions for all
1,093 listings of lengths 0 through 6 over three values, using both exact
and oversized bounds. For each nonempty listing, removing the required
pair for index zero from the grid broke coverage.

SHA-256 including the final LF

```text
98895c9da327304a86885cc8532db3a0cd5cc55e0e82d6f9a221b5d5e6b95ffd  statement
bddd88ac8b43a474417cdf68c3b663a849c1d0c9dc6dbe4be516c3c2916e8b9c  least_occurrence_selection.miz
```
