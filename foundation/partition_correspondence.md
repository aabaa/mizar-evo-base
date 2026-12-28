# Partition refinement and equivalence classes

**Comparison.** Four original Base statements passed separately. The
combined reflexivity and transitivity statement stopped after the same
failure twice. The package contains only the four successful sources.

**Formal acceptance.** Declaration admission and independent certification
remain open. No pin, qualification, trace reuse or MML credit follows
from these comparisons.

## Refinement on supplied partitions

Use the [three partition conditions](src/partition_projection.miz#L31-L37)
on a set A. Each object in P is a nonempty set contained in A, each
point of A lies in a block, and any two blocks containing that point
are equal. Write P ≤ Q when every set C in P is contained in some set
D in Q. The order here concerns the blocks alone. The
[earlier fiber criterion](partition_fiber_inclusion.md) also has projections
and a supplied map between partitions.

[RefinementAntisymmetry](src/refinement_antisymmetry.miz#L20-L34) proves
P = Q for any two partitions of A with P ≤ Q and Q ≤ P. For C in P,
[follow the two inclusions](src/refinement_antisymmetry.miz#L42-L111)
to get C ⊆ D ⊆ F with D in Q and F in P. A point of C lies in both C
and F, so C = F. Extensionality then gives C = D. Applying the argument
in both directions gives equality of the families.

### Stopped comparison

The exact mathematical statement of the separate attempt was

    ∀ A, P with P a partition of A,
      P ≤ P and
      (∀ Q, R partitions of A with P ≤ Q and Q ≤ R, P ≤ R).

For reflexivity choose C itself. For transitivity follow C ⊆ D in Q
and D ⊆ F in R, then use subset transitivity. The correction grouped
the partition conditions and made the last witness explicit. Both
attempts returned `kernel.theorem.unproved` without locating a step.
Neither law receives comparison credit. Both source versions are in
the local archive. These inputs contain no projections or composition.

## Correspondence

- [PartitionEquivalence](src/partition_equivalence.miz#L38-L56) starts
  with any partition Q of A. [Separation](src/partition_equivalence.miz#L15-L21)
  on A × A constructs E by retaining pairs lying in some C × C with C
  in Q. Thus E(x,y) holds exactly when x and y share a block. The
  diagonal is exactly A. For every C in Q and x in C, the entire
  [row at x](src/partition_equivalence.miz#L95-L148) is C, since any
  other witnessing block meets C at x. Every point of A has such a
  row in Q. Equal rows at the ends of an edge give symmetry and
  transitivity.
- [EquivalencePartition](src/equivalence_partition.miz#L38-L57) takes
  E ⊆ A × A reflexive on A, symmetric and transitive, and the supplied
  family Q of its rows. Every member of Q is a row at some point of A
  and every point of A has its row in Q. Reflexivity puts the point in
  its row. [Changing the representative](src/equivalence_partition.miz#L144-L184)
  to any member preserves that row by symmetry and transitivity. This
  gives equality of intersecting blocks. The proof recovers E(x,y)
  exactly by sharing a block, and the diagonal gives coverage.
- [FiberPartition](src/fiber_partition.miz#L51-L70) takes a total
  single-valued surjection F ⊆ A × B and the supplied family Q of its
  fibers. Every block is the full fiber of some b in B, and every b
  has its fiber in Q. Surjectivity makes the blocks nonempty and
  totality gives coverage. For C in Q and x in C, [membership in C](src/fiber_partition.miz#L188-L244)
  is equivalent to sharing an output with x. Single-valuedness forces
  that output to label C, so intersecting blocks have the same members.
  [SurjectionFibers](surjection_fibers.md#surjectionfibers) treats the
  pointwise relation alone.

All row and fiber tests range over arbitrary objects. The statements
use set witnesses for members of a family so the right operand of
membership has type set. For empty A the partition is empty, the square
forces E empty and a surjection forces B empty. Neither converse asserts
that a family exists. No quotient or factor map is required.

## Isolated comparison record

Base parent `7856854d9359877789a7b32e38ea76747c484ef1`.
The comparator's embedded checkout was clean at
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. Its ELF build ID
`70ab2d00e6d30c48ab3fd6327c20e947309faa63` and SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`
match the [existing comparison record](partition_projection.md#comparison-evidence).
The binary and input hashes matched before and after each invocation.

Eight invocations, one in each fresh directory under
`/tmp/base32-order.cjpG5Kqf`. Each had one new theorem, the four package
files and `subset.miz`. The last four also had `relations.miz`. No earlier
theorem or combined package was checked. Each invocation emitted one
JSON line and zero stderr bytes. The exact command in each directory was

```sh
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 taskset -c 8 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

| Directory | Exit | stdout bytes | Wall seconds | Peak RSS KiB |
| --- | ---: | ---: | ---: | ---: |
| preorder | 1 | 143 | 0.31 | 35456 |
| preorder-correction1 | 1 | 143 | 0.35 | 35460 |
| antisymmetry | 1 | 164 | 0.34 | 35460 |
| antisymmetry-correction1 | 0 | 93 | 0.39 | 35456 |
| graph | 1 | 144 | 0.49 | 35460 |
| graph-correction1 | 0 | 93 | 0.57 | 35460 |
| classes | 0 | 93 | 0.56 | 35460 |
| fibers | 0 | 93 | 0.57 | 35464 |

The antisymmetry correction explicitly witnesses the set with the same
members. The graph correction uses a private predicate for the row law
before specializing it. In all three corrections the public statement
was byte-identical from the theorem line through the LF preceding
`proof`. The distinct stdout records in order of first occurrence were

```jsonl
{"command":"check","error":"base: partition_refinement: kernel.theorem.unproved","kind":"command_finished","schema_version":1,"success":false}
{"command":"check","error":"base: refinement_antisymmetry: subset.source.unsupported_or_inconsistent","kind":"command_finished","schema_version":1,"success":false}
{"command":"check","error":null,"kind":"command_finished","schema_version":1,"success":true}
{"command":"check","error":"base: partition_equivalence: kernel.theorem.unproved","kind":"command_finished","schema_version":1,"success":false}
```

SHA-256 values for shared files, individual sources, statements and streams

```text
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
44b34c86d005da66a8511bd593bf996f990216fc3167ab5dfd7379eae1be86b4  preorder/foundation/src/partition_refinement.miz
6ed4a654ae39578158815e34e934f647b41f925da23fe91bfb8e7c7b6746b73f  preorder-correction1/foundation/src/partition_refinement.miz
854665c93d32fa2d4d0d237951c49fa341ee93a7c34e883f05442248c9638b30  antisymmetry/foundation/src/refinement_antisymmetry.miz
a92917f50eb5fe54d771445a7f47862af68d34d83e34e80ec134433ee30a6bda  antisymmetry-correction1/foundation/src/refinement_antisymmetry.miz
2a72bc88e55aca8c7a86ce68e02bfbad61065306aadcb39c32ad898758af9338  graph/foundation/src/partition_equivalence.miz
4a167ff11be1875a295c24500f84be42c196daa2b9314621eb1b35ff9ab5109b  graph-correction1/foundation/src/partition_equivalence.miz
39cac662b29215fa90c4a2694378bfc6f342ffa52a8851673693eecf7474be73  classes/foundation/src/equivalence_partition.miz
e1f77d22a351794f6586ba2242c555b5dadffcf954316a534c255f4e0b2fb8c5  fibers/foundation/src/fiber_partition.miz
542c37500fbbb60727eee5cafca62302195cb09f6e3e84b8b91a1b1251bacbe2  preorder statement
fcef23f6a297a08bdeb5f58a16c1d1f72efb6eb7112d7ac80ce83fcfd6be857a  antisymmetry statement
722dae89d641d4337262d3c0cad8a74107c9f3a9b4481c6e955b1a1fb30e59e0  graph statement
dd72313b215f92ff925c767c2c6da6e0476f21ea5d6a4c02431238f2c54de7fb  classes statement
480d95469782b7fb11c6cb825d8877da813b5a009c4940a15e6b811920350789  fibers statement
e52940a4c9ef19bd6b3bdcd5e90bbbca0b160dd2e5cdc4a7a394915ce63485e0  stdout both preorder runs
2e9cd53b29d7c83fd7518b67490cad451c7e7d08676cb6240b2121e55a2d8498  stdout initial antisymmetry
148a6d768360e3b121fd27f5c4d0d7a820398e4a9161d1537b5aadbd67a0e774  stdout initial graph
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  stdout all four successes
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  stderr all eight runs
```

Raw sources, commands, exits, streams, hashes and resource logs are
preserved locally in `/tmp/base32-order.cjpG5Kqf/comparisons.tar.gz`
(SHA-256 `4cce56a1fb4343e4911b7c5274d21cd00e7f864f3576e9a453b5f4117f94d920`).
