# Equivalence classes in a supplied candidate set

**Comparison.** [BoundedRowFamily](src/bounded_row_family.miz#L45-L65)
passed in isolation. For any supplied set B it constructs the unique
family Q of all exact rows available in B. B can omit rows and contain
unrelated objects.

**Formal acceptance.** Declaration admission and independent certification
remain open. This original Base result carries no pin change, qualification
or MML credit.

## Construction and identity

Write E(x,y) for membership of the ordered pair in E. Keep the
[four hypotheses](src/equivalence_partition.miz#L40-L44) on A and E
from Base #32. E is contained in A × A and reflexive on A. Symmetry
and transitivity apply to all objects. For a set C let Row(x,C) mean
that for **every object** y, y ∈ C iff E(x,y).

The [two cuts](src/bounded_row_family.miz#L22-L43) use the existing
[Separation derivation](interface.json#L19) on A and B respectively.
In each case the partial identity on qualifying inputs is functional
by equality. Extensionality determines each set by its membership law.

    y ∈ Cₓ  ⇔  y ∈ A ∧ E(x,y)
    z ∈ Q   ⇔  z ∈ B ∧ ∃ C set (z = C ∧ ∃ x ∈ A Row(x,C))

For x ∈ A the [square bound](src/bounded_row_family.miz#L91-L129)
puts every E-successor in A, so Row(x,Cₓ) holds even when testing
objects outside A. Reflexivity puts x in Cₓ. This constructs one
row at a time without collecting them into an unbounded family.

The set witness C makes membership in C well typed for an arbitrary
object z. The theorem gives Q ⊆ B and [U = Q](src/bounded_row_family.miz#L80-L89)
for every set U satisfying the displayed family law. For **any** x ∈ A
and C with Row(x,C), [use C and x as witnesses](src/bounded_row_family.miz#L131-L154)
to get C ∈ Q iff C ∈ B. Neither existence nor uniqueness of the cut
requires B to contain all rows.

## When the supplied-family results apply

The following are mathematical consequences. The comparison imported
only `relations` and `subset` and used no earlier theorem or proof trace.

1. The law for z gives the first [row condition](src/equivalence_partition.miz#L45-L49)
   for Q. For each x ∈ A the second condition holds at x precisely when
   B contains a set C with Row(x,C). The same witness works in both
   directions by the retention equivalence.
2. When every x ∈ A has such a witness in B, all six premises of
   [EquivalencePartition](src/equivalence_partition.miz#L38-L57) hold.
   Its conclusions give nonempty blocks contained in A, coverage,
   equality of meeting blocks and E(x,y) iff x and y share a block.
   Symmetry and transitivity enter here. With another family P satisfying
   both row conditions for the **same** A and E, this also supplies all
   premises of [RowFamilyUniqueness](src/row_family_uniqueness.miz#L30-L47),
   so P = Q.
3. For example, start with a supplied partition P of A under the three
   [original conditions](src/partition_equivalence.miz#L38-L44). Take the
   E given by [PartitionEquivalence](src/partition_equivalence.miz#L45-L56).
   Its square, diagonal, symmetry and transitivity laws give the four
   hypotheses above. Each block has a point in A and is the exact row
   there. Every point of A has its row in P. Thus for arbitrary B,
   **Q = B ∩ P**. Every block in the intersection survives. Conversely
   a retained row at x equals the block supplied by P at x by
   extensionality on all objects. In particular B = P supplies every
   required witness and recovers P.

If A is empty no representative exists and Q is empty for every B.
For nonempty A and B empty, Q is empty and fails coverage. The theorem
provides no general bound containing all rows and makes no unrestricted
quotient existence claim.

## Isolated comparison record

Base parent `dea977619126614c01e99b72485379d360a547f0`, tree
`1434cd3b6fdacbe0a17ed955e3b982cb1772df74`. The comparator's embedded
checkout was clean at `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
ELF build ID `70ab2d00e6d30c48ab3fd6327c20e947309faa63` and SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`
matched the [#33 record](family_uniqueness.md#comparison-evidence).
Binary and input hashes matched before and after the run.

One invocation in `/tmp/base33-bounded.YQ0uLm1o/initial` with one new
theorem, five private definitions and the six unchanged files listed
below. No prior test or combined package was run.

```sh
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 taskset -c 5 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

Exit 0 on the first attempt, 0.25 user and 0.22 system CPU seconds,
0.48 wall seconds, peak RSS 35456 KiB. Stderr was empty. Stdout had
one line of 93 bytes including the LF.

```json
{"command":"check","error":null,"kind":"command_finished","schema_version":1,"success":true}
```

SHA-256 values, with the statement spanning the theorem line through
the LF before `proof`

```text
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
2910881f3e39ccbad24936f5db113a1f101cb74c34165a5c0b16b5d267b4d05b  foundation/src/bounded_row_family.miz
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
d460c637fc2f00210168425742bc49a16669dd1163554abf37dcc51404e9847e  statement
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  stderr
```

Raw inputs, statement, command, exit, streams, identity checks, resource
log and manifests are in `/tmp/base33-bounded.YQ0uLm1o/comparisons.tar.gz`
(SHA-256 `2c47c19b355e76fcf7dbf392af83acefac6cfa2343cab505e54c683a8ecaa23f`).
