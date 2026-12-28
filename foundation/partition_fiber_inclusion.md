# Fiber inclusion under partition refinement

**Comparison status.** [PartitionFiberInclusion](src/partition_fiber_inclusion.miz#L39-L102)
passed in isolation. For any fine block C and coarse block D it proves

    (C,D) ∈ H  ⇔  C ⊆ D  ⇔  ∀ x object, (x,C) ∈ Pfine ⇒ (x,D) ∈ Pcoarse.

The pointwise composition comparison stopped after two corrections.
Only the independent block criterion is in the package.

**Formal status.** Admission and independent certification remain open.
This is original Base mathematics with no pin change or MML credit.

## Hypotheses and proof

Both partitions of A and both projections are supplied. For each of
(Qfine, Pfine) and (Qcoarse, Pcoarse), the statement retains the three
partition conditions and ten projection clauses of
[PartitionProjectionGraph](src/partition_projection.miz#L31-L58).
The [inner guard](src/partition_fiber_inclusion.miz#L87-L99) groups the
two exact fiber laws, fine surjectivity and coarse single-valuedness
with totality and containment for H.

Refinement says each C in Qfine lies in some D in Qcoarse. Independently,
H is a supplied subset of Qfine × Qcoarse with exactly one output per fine
block. Each linked pair satisfies C ⊆ D. No edge between the two particular
blocks being tested is required.

* [The exact fibers](src/partition_fiber_inclusion.miz#L139-L194) turn
  containment into the pointwise implication and conversely, for all x.
* [To recover an edge](src/partition_fiber_inclusion.miz#L222-L298), suppose
  C ⊆ D. Let G be the output already supplied by H at C. Then C ⊆ G.
  Fine surjectivity supplies x projecting to C. Consequently x lies in
  both D and G, so both are coarse outputs at x. Single-valuedness forces
  D = G. The other direction is the containment law of H.

The [membership projection](membership_projection.md) and
[arbitrary partition projection](partition_projection.md) each treat one
partition. [Cancellation](partition_constant_factorization.md) compares
two candidate relations after one projection. Here a pair of blocks from
different partitions can be tested using their two fibers alone. No earlier
theorem module is imported. The stopped existence question is unchanged.

## Pointwise composition remains open in comparison

Under the same hypotheses the full candidate requires both the linked
fiber implication above and, for every pair of objects x and y,

    (x,y) ∈ Pcoarse  ⇔  ∃ C set, (x,C) ∈ Pfine and (C,y) ∈ H.

The mathematical argument is short. A coarse edge puts x in A by the
product bound. Fine totality gives C over x and H supplies its output D.
Fiber inclusion puts (x,D) in Pcoarse. Single-valuedness gives D = y,
so C witnesses the right side. Conversely, the fine product bound puts
a witnessing C in Qfine. Its supplied output D equals y by single-valuedness
of H, and fiber inclusion gives the coarse edge. Outside A neither graph
has an input. For empty A both partitions and projections are empty, and
the product bound makes H empty. This argument constructs no map.

## Isolated comparison record

Base parent `76de6d0ccaae357f06f41bfbf690361f5b7c553b`.
The comparator's embedded checkout was clean at
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. The ELF build ID was
`70ab2d00e6d30c48ab3fd6327c20e947309faa63`. SHA-256 before and after
was `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`,
matching the [prior record](partition_projection.md#comparison-evidence).

Five invocations, each in a fresh directory with one candidate theorem,
the same two definition modules and four package files. Each emitted one
JSON record and zero stderr bytes. All seven input hashes matched after
each run. The limits were CPU 6 only, 55 CPU seconds, 59 wall seconds
and 2 GiB address space. The exact command ran once in each directory
listed under `/tmp/base31-refinement.xcYtKvNY/`.

```sh
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 taskset -c 6 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

| Directory | Theorem | Exit | stdout bytes | Wall seconds | Peak RSS KiB |
| --- | --- | ---: | ---: | ---: | ---: |
| `initial` | Compatibility | 1 | 161 | 0.60 | 35460 |
| `correction1` | Compatibility | 1 | 143 | 0.56 | 35456 |
| `correction2` | Compatibility | 1 | 143 | 0.68 | 38896 |
| `fibers` | Fiber inclusion | 1 | 166 | 0.54 | 35464 |
| `fibers-correction1` | Fiber inclusion | 0 | 93 | 0.60 | 35460 |

The first correction grouped quantified assumptions in private predicates.
The second specialized guarded implications and separated inputs inside
and outside A. The same unproved result recurred without a step location,
ending that branch. The independent criterion first lacked an explicit
witness step. Its correction [exhibits the common point](src/partition_fiber_inclusion.miz#L243-L289).
The public statement stayed byte-identical within each branch. SHA-256
from the theorem line through the line before `proof`, including its LF,
was `d5119a9537519a85d941e3761927f26fbee1e0965055bb587ca51aac5ccce359`
for compatibility and
`0f7039f82beb63102f989fbe49a491d7e11c64e478d2e4dcdf28e9fafa3757fb`
for fiber inclusion.

Raw stdout in invocation order

```jsonl
{"command":"check","error":"base: partition_refinement: subset.source.unsupported_or_inconsistent","kind":"command_finished","schema_version":1,"success":false}
{"command":"check","error":"base: partition_refinement: kernel.theorem.unproved","kind":"command_finished","schema_version":1,"success":false}
{"command":"check","error":"base: partition_refinement: kernel.theorem.unproved","kind":"command_finished","schema_version":1,"success":false}
{"command":"check","error":"base: partition_fiber_inclusion: subset.source.unsupported_or_inconsistent","kind":"command_finished","schema_version":1,"success":false}
{"command":"check","error":null,"kind":"command_finished","schema_version":1,"success":true}
```

Input and output SHA-256 values

```text
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
4961b9a300ecbaf68e72c32e3b9f1df12beede5f0dacc6fef75f104a094bd088  initial/foundation/src/partition_refinement.miz
032787ffb721c01d8d680229aa58b4a7334e0ca8951c18e37bf8d0cdf582e90f  correction1/foundation/src/partition_refinement.miz
b3508031214e27951559da8a0766a4089679068491a21e664d2dd37fe43bec23  correction2/foundation/src/partition_refinement.miz
d17a34d88ef7c10cc1a4def5df8847043e62e112369b2458d7f86ac8b54c7263  fibers/foundation/src/partition_fiber_inclusion.miz
b9c16483758054223f7ca80b097d964fcfa5a8ac688203b41ca51deed475ddf1  fibers-correction1/foundation/src/partition_fiber_inclusion.miz
bda4fc0382652cffb92071b1f7bb3ad9c4743049a457c6444d1844c347b1f5e2  initial/stdout
e52940a4c9ef19bd6b3bdcd5e90bbbca0b160dd2e5cdc4a7a394915ce63485e0  correction1/stdout
e52940a4c9ef19bd6b3bdcd5e90bbbca0b160dd2e5cdc4a7a394915ce63485e0  correction2/stdout
f42094e43655c7089514240d59b88d4e3963cdcb732a99a33e5daff80ea92b7d  fibers/stdout
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  fibers-correction1/stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  all stderr
```

The local archive `/tmp/base31-refinement.xcYtKvNY/comparisons.tar.gz`
contains all original inputs, commands, exits, stdout, stderr, resource
logs and hash manifests. Its SHA-256 is
`7ec3b58b1e1b84e7933b89884a7a90eda91d6d8e48433d0fd756b6a78d933817`.
