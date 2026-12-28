# Projection onto a supplied partition

[PartitionProjectionGraph](src/partition_projection.miz#L31-L58) takes two
sets A and Q. Every member of Q equals a nonempty set C contained in A,
the blocks cover A, and blocks meeting at a point of A coincide. Containment
puts every possible meeting point in A. The set witness for each object
in Q makes membership in C well typed. There is no bound on the number
of blocks.

## Why the graph exists and is unique

With [CartesianProductDef](src/relations.miz#L20-L25) as the bound,
[IncidenceDef](src/partition_projection.miz#L23-L29) uses
[Separation](interface.json) to retain precisely the objects p satisfying

    p ∈ A × Q  and  ∃ x object, C set (p = (x,C) and x ∈ C).

The partial identity on qualifying pairs is functional by equality.
Extensionality gives [uniqueness](src/partition_projection.miz#L86-L92)
because the membership test covers every object, including nonpairs.

Injectivity of the [ordered pair](src/relations.miz#L8-L18) identifies
the coordinates in both tests. For C in Q, [the fiber](src/partition_projection.miz#L94-L106)
is exactly C since every x in C already belongs to A. Each incidence
[witnesses an image and a preimage](src/partition_projection.miz#L108-L152).
Coverage gives totality and nonemptiness gives surjectivity. Overlap
gives [single-valuedness](src/partition_projection.miz#L154-L164) even
when both outputs are quantified as objects.

If x and y have equal images, that image contains both. Conversely,
[a shared block](src/partition_projection.miz#L166-L205) meets each
image at its corresponding point, so both images equal that block.
If A or Q is empty, [both are empty](src/partition_projection.miz#L207-L214)
by surjectivity or totality respectively, and the product forces P to be empty.

For [Base #30](membership_projection.md), supply the nonempty members of
{A ∩ B, A ∖ B}. The two sides cover A and are disjoint, and removing empty
sides preserves coverage. Sharing a block then means agreeing on membership
in B. This specialization imports no earlier proof. The present theorem
constructs only P for a supplied Q.

## Comparison evidence

One fresh, isolated comparison passed on the first invocation against Base
`b71c34322aa66bb6f70b115742eeccb63fbc8738` plus the new candidate.
The comparator's embedded build path pointed to a clean checkout at
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. The binary had ELF build ID
`70ab2d00e6d30c48ab3fd6327c20e947309faa63` and SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.

The isolated workspace contained the two unchanged definition modules,
the new module (three private definitions and one theorem), and the four
unchanged package files below. SHA-256 hashes matched before and after
the run.

```text
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
8ec9b63159312723d27bdbbd1441e4a14f28991abb606f6cf9b0850251c0a38c  foundation/src/partition_projection.miz
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
```

The exact command used one CPU with limits of 55 CPU seconds, 59 wall
seconds and 2 GiB of address space.

```sh
cd /tmp/base-partition-projection.Z2st23Ix/initial
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 taskset -c 7 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

Exit 0, one JSON record on stdout (93 bytes), empty stderr. Elapsed time
was 0.56 s and peak resident memory was 35,268 KiB.

```json
{"command":"check","error":null,"kind":"command_finished","schema_version":1,"success":true}
```

Output SHA-256 hashes

```text
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  stderr
```

**Formal status.** This original Base candidate remains pending admission
and independent certification. The record reports command success only.
EQREL_1 D4 provides context for the hypotheses. D9 and T65 motivate
downstream work. No article credit is claimed.
