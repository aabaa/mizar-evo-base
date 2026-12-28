# Uniqueness of supplied rows and fibers

**Comparison.** Two original Base theorems passed in isolation.
The two-partition correspondence stopped after the same diagnostic
twice. Only the two successful sources are in the package.

**Formal acceptance.** Declaration admission and independent certification
remain open. These results carry no qualification, pin change or MML credit.

## Two partitions and their common-block relations

The stopped statement `PartitionRelationUniqueness` takes arbitrary sets
A, P, Q, E, F. For (U,R) equal to (P,E) and (Q,F), require precisely
the [partition and common-block conditions](src/partition_equivalence.miz#L38-L48)
below. Lowercase letters range over objects, uppercase letters over sets.
Write R(x,y) for membership of the ordered pair in R.

    ∀ z ∈ U, ∃ C, z = C ∧ C ⊆ A ∧ ∃ u (u ∈ C)
    ∀ x ∈ A, ∃ C ∈ U, x ∈ C
    ∀ x ∈ A, ∀ C,D ∈ U, x ∈ C ∧ x ∈ D ⇒ C = D
    R ⊆ A × A
    ∀ x,y, R(x,y) ⇔ ∃ C ∈ U, x ∈ C ∧ y ∈ C

The two conclusions were

    (P = Q ⇔ (∀ x,y, E(x,y) ⇔ F(x,y)))  ∧  (P = Q ⇔ E = F).

**Mathematical proof.** If P = Q, the same block witnesses both tests.
If the tests agree, take C ∈ P. Nonemptiness gives x ∈ C, so x ∈ A.
Coverage gives D ∈ Q with x ∈ D. For every object y,

    y ∈ C  ⇔  E(x,y)  ⇔  F(x,y)  ⇔  y ∈ D.

Indeed, C witnesses E(x,y) whenever y ∈ C, and any witness to E(x,y)
meets C at x and hence equals C. The same reasoning applies to D.
Thus C = D by extensionality. This proves P ⊆ Q. Interchanging the
two supplied pairs proves Q ⊆ P, so P = Q. The square bounds ensure
every member of either graph is a pair, hence pointwise agreement
gives E = F by extensionality. Equality gives agreement by substitution.

The original and the correction both returned `kernel.theorem.unproved`.
The correction named the common-block test and specialized the pair
and row laws explicitly. Neither diagnostic located a proof step.
The branch stopped there. The argument above has no comparison pass.

## Supplied families that passed

[RowFamilyUniqueness](src/row_family_uniqueness.miz#L30-L47) takes one
E ⊆ A × A, reflexive on A, symmetric and transitive. Both P and Q meet
the [two row conditions](src/equivalence_partition.miz#L45-L49).
Every member is a set C representing the full row of some x ∈ A, and
every x ∈ A has its full row in the family. For C ∈ P, keep its
representative x and [obtain D in Q at x](src/row_family_uniqueness.miz#L72-L109).
For every y, membership in C and D is equivalent to E(x,y). Thus
C = D, so C ∈ Q. The reverse inclusion follows in the same way.
The row conditions alone drive uniqueness. The equivalence laws are
retained as supplied. No partition property is assumed.

[FiberFamilyUniqueness](src/fiber_family_uniqueness.miz#L45-L68)
takes F ⊆ A × B and G ⊆ A × C, each total, single-valued and onto.
The [exact family conditions](src/fiber_partition.miz#L51-L61) apply
to P for F and Q for G. Every member is a set equal to the full fiber
of a target element and every target element has its full fiber in
the family. The [same-fiber hypothesis](src/equal_fiber_subsets.miz#L68-L70)
is

    ∀ x,u,b,d,c,e, x ∈ A ∧ u ∈ A ∧ F(x,b) ∧ F(u,d) ∧ G(x,c) ∧ G(u,e)
                     ⇒ (b = d ⇔ c = e).

For D ∈ P with label b, [take x over b](src/fiber_family_uniqueness.miz#L203-L230)
by surjectivity. Totality supplies c with G(x,c). Take the fiber L ∈ Q
at c. If F(u,b), the product bound puts u in A. Choose e with G(u,e).
The [comparison at x and u](src/fiber_family_uniqueness.miz#L101-L165)
gives c = e because b = b. This proves G(u,c). The reversed test
gives the converse. Thus D and L agree on every object, so D = L.
Applying the argument in both directions gives P = Q. The target sets
and output labels may differ.

The earlier results establish properties of one supplied family or
compare subsets of the targets. Here the conclusions identify two
supplied families as sets. For empty A the row families are empty,
and surjectivity forces both targets and fiber families empty.
Neither proof constructs a family or uses a prior theorem, projection,
refinement law, factor map or proof trace.

## Comparison evidence

Base parent `5f368a0a49df2f3d660526e3c9b33738a096e4fc`, tree
`a98e25aef1a80b6711829181e8949fd710db5250`. The comparator's embedded
build directory was a clean checkout at
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. ELF build ID
`70ab2d00e6d30c48ab3fd6327c20e947309faa63` and SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`
matched the [prior record](partition_correspondence.md#isolated-comparison-record).
The comparator and seven input files matched their pre-run hashes
after each invocation.

Five fresh directories under `/tmp/base32-uniqueness.nyAokbwP`, one new
theorem per directory. No old theorem or combined package was checked.
Each command produced one JSON line and zero stderr bytes.

```sh
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 taskset -c 5 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

| Directory | Exit | stdout bytes | CPU seconds (user + system) | Wall seconds | Peak RSS KiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| partitions | 1 | 152 | 0.30 + 0.20 | 0.51 | 35460 |
| partitions-correction1 | 1 | 152 | 0.30 + 0.19 | 0.50 | 35456 |
| rows | 1 | 162 | 0.21 + 0.20 | 0.42 | 35464 |
| rows-correction1 | 0 | 93 | 0.26 + 0.20 | 0.47 | 35456 |
| fibers | 0 | 93 | 0.40 + 0.22 | 0.62 | 35456 |

The row correction [explicitly witnesses D](src/row_family_uniqueness.miz#L95-L104)
as the set with the same members as C. Both corrections preserved the
statement bytes from `theorem` through the LF before `proof`. The distinct
stdout records in order of first occurrence were

```jsonl
{"command":"check","error":"base: partition_relation_uniqueness: kernel.theorem.unproved","kind":"command_finished","schema_version":1,"success":false}
{"command":"check","error":"base: row_family_uniqueness: subset.source.unsupported_or_inconsistent","kind":"command_finished","schema_version":1,"success":false}
{"command":"check","error":null,"kind":"command_finished","schema_version":1,"success":true}
```

SHA-256 values for shared inputs, individual sources, statements and streams

```text
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
a1a982ad6fead2c618a495672c6a6e9de2ab5b58b64bc049680dc7874484708d  partitions-correction1/foundation/src/partition_relation_uniqueness.miz
af47ad57fdb1c8fa56ee19ac025b153b9ba086a8cc2c8c53040bdf43e73230ff  partitions/foundation/src/partition_relation_uniqueness.miz
b7994a2a97923b60025803406ca097d718a2be3f96b4662ec1747804dc8fc345  rows/foundation/src/row_family_uniqueness.miz
552903491ed2508b8fa7e8ae5de188f749208bd10413571a0e7f637d927cae59  rows-correction1/foundation/src/row_family_uniqueness.miz
7e5833e27b11805001556753f367093f59f1684b61f00b9f3aa71bd3d80d04db  fibers/foundation/src/fiber_family_uniqueness.miz
213146967bae6c418524c1eac7a2da8e9357788b3678d754066f2d595a7dd6a6  partitions/statement
2fe97869915bab259033f19ed406a5a2f1a48eee897ac5a86dccaa025fb52448  rows/statement
8995b19948775585597f87635efefbe533763d8031aceab0cee316049549e555  fibers/statement
973bffb31640209e669c9fb6a5198485e3e03f041c4a36f7811e4f5dd698e9bb  stdout both partition runs
ecc3be41085bf123d3ed10b967d7251e79f353565a9e1cb3cca9bb62fa96b232  rows/stdout
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  stdout both successes
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  stderr all five runs
```

The local archive `/tmp/base32-uniqueness.nyAokbwP/comparisons.tar.gz`
contains all five original inputs, statements, commands, exits, streams,
hashes and resource logs. Its SHA-256 is
`6d41b07f5bea801b905a6d1646bf6c0d9ba64a2748893cdde367a06645acbd0f`.
