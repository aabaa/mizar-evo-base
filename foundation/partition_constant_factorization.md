# Cancellation through a supplied partition projection

**Comparison result.** [PartitionProjectionCancellation](src/partition_projection_cancellation.miz#L29-L60)
passed in isolation. This original Base result establishes uniqueness of
a possible factor. The full `PartitionConstantFactorizationGraph` comparison
failed twice and stopped. Its source is outside the active package.

**Formal status.** Admission and independent certification remain open.
There is no pin, native Function, or MML coverage claim.

## What cancellation proves

The statement keeps the three partition conditions and ten conditions on
the supplied P from [PartitionProjectionGraph](src/partition_projection.miz#L31-L58).
Single-valuedness and surjectivity are grouped with the bounds on U and V.
For any U, V ⊆ Q × Y, equality U = V is equivalent to the following test
for every pair of objects x, y.

    (∃ D set, (x,D) ∈ P and (D,y) ∈ U)  ⇔  (∃ D set, (x,D) ∈ P and (D,y) ∈ V)

For C ∈ Q, surjectivity supplies x with (x,C) ∈ P. Single-valuedness
forces every D in either test at x to equal C. Conversely C itself
witnesses the test for every entry in its row. Thus [the rows agree](src/partition_projection_cancellation.miz#L92-L145).
The two product bounds exclude extra objects, so [extensionality](src/partition_projection_cancellation.miz#L146-L155)
gives U = V. Equality immediately gives the converse. If Q or Y is empty,
both graphs are empty by the bounds.

If both tests describe the same R, they agree with each other. This proves
uniqueness even among candidates that have no assumed totality or
single-valuedness. The nonempty membership classes of [Base #30](membership_projection.md)
give the two-side example when supplied with the same partition and
projection laws. Neither earlier theorem is imported or reconstructed.

## Full goal that remains open

For sets A, Q, P satisfying the full conditions above, let Y be any set
and R ⊆ A × Y have exactly one output per x ∈ A. For each C ∈ Q,
x, u ∈ C and y ∈ Y, require (x,y) ∈ R iff (u,y) ∈ R. The intended
Separation on Q × Y has the following law for every object p.

    p ∈ F  ⇔  p ∈ Q × Y and ∃ C set, y object
                (p = (C,y) and ∃ x object (x ∈ C and (x,y) ∈ R))

The goal requires F ⊆ Q × Y, total on Q, single-valued and unique among
all subsets of Q × Y satisfying, for every pair of objects x, y,

    (x,y) ∈ R  ⇔  ∃ C set ((x,C) ∈ P and (C,y) ∈ F).

The intended argument uses a member of each nonempty block to witness an
output. Constancy transfers an output to any other member, where uniqueness
in R applies. The incident block of x witnesses the forward implication.
In the reverse direction its membership in the product puts C in Q, so
the fiber law puts x in C and constancy transfers the witnessed row to x.
If either A or Q is empty, both are empty and P, R and F are empty.
These are mathematical explanations of the stopped goal. The successful
comparison covers only cancellation.

## Isolated comparison record

Base parent `a8ea0a3e04f8374461b64e823227dae1ebb2654f`.
The executable's embedded checkout was clean at
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. Its ELF build ID
`70ab2d00e6d30c48ab3fd6327c20e947309faa63` and SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`
match the [projection record](partition_projection.md#comparison-evidence).

Three invocations, each in a fresh directory with one new theorem. Each
produced one JSON record and zero bytes on stderr. No prior theorem
module was included. Limits were one CPU, 55 CPU seconds, 59 wall
seconds and 2 GiB address space, offline and locked.

| Directory | Goal | Exit | stdout bytes | Wall seconds | Peak RSS KiB |
| --- | --- | ---: | ---: | ---: | ---: |
| `initial` | Full factorization | 1 | 155 | 0.69 | 41028 |
| `correction1` | Full factorization | 1 | 155 | 0.69 | 41000 |
| `cancellation` | Independent cancellation | 0 | 93 | 0.49 | 35464 |

The correction separated fiber specialization and the competing bound.
The public statement stayed byte-identical. Both failures gave the first
record below, with no failing step identified. The second record belongs
only to cancellation.

```jsonl
{"command":"check","error":"base: partition_constant_factorization: kernel.theorem.unproved","kind":"command_finished","schema_version":1,"success":false}
{"command":"check","error":null,"kind":"command_finished","schema_version":1,"success":true}
```

The exact command was run once in each of
`<comparison-evidence>/initial`,
`<comparison-evidence>/correction1` and
`<comparison-evidence>/cancellation`.

```sh
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 taskset -c 7 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- <fixed-comparator>/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

The following SHA-256 values cover the six shared inputs, the seventh
input in each directory and the captured outputs. All inputs matched
before and after each invocation.

```text
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
3a83285d0bdc2330df3aa6aa84978963f8a7741f606201dbd664349796f734e9  initial/foundation/src/partition_constant_factorization.miz
d413645fc17d9110664ab667e16180ece342c8dbd0503bb1a0460b7e596563fa  correction1/foundation/src/partition_constant_factorization.miz
2827d6ae03edc0c07b365766b39943b9a0c856731b0cfceaa72f0824af06f2fc  cancellation/foundation/src/partition_projection_cancellation.miz
d181dc56d338759ea651c5dbbebacda3eab0f3062fa6ddcf55efd02da037e0fb  initial/stdout and correction1/stdout
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  cancellation/stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  all stderr
```

Raw inputs, commands, exits, stdout, stderr and resource logs are preserved
locally in `<comparison-evidence>/comparisons.tar.gz`
(SHA-256 `78597e73e683b37f25da5d6505cbd1e2774cc9bf8a7ffec5fc0d9a25c7411a3e`).
