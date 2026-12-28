# Cancellation and fibers of a supplied surjection

**Comparison.** Both original Base theorems passed separately on the first
proof correction. **Formal acceptance.** Declaration admission and independent
certification remain open. No factor map is constructed or assumed. The
[earlier existence stop](partition_constant_factorization.md#full-goal-that-remains-open)
stands.

## Shared hypotheses

For all sets A, Q, P, assume exactly the following, with lowercase variables
ranging over objects and (x,q) denoting [ordered_pair](src/relations.miz#L14-L18).

- P ⊆ A × Q.
- For every x ∈ A there exists q ∈ Q with (x,q) ∈ P.
- For all x, q, r, if (x,q) ∈ P and (x,r) ∈ P then q = r.
- For every q ∈ Q there exists x ∈ A with (x,q) ∈ P.

[PartitionProjectionCancellation](src/partition_projection_cancellation.miz#L29-L60)
requires partition and incidence laws and tests set-valued intermediates.
[MembershipEquivalence](src/membership_equivalence.miz#L13-L31) compares
membership in a fixed set. [PartitionProjectionGraph](src/partition_projection.miz#L31-L58)
identifies images by a common block. Here Q is arbitrary. Both new statements
expand all private predicates into quantified formulas on the supplied graphs.

## SurjectionCancellation

[Exact statement](src/surjection_cancellation.miz#L30-L43).
For all sets Y, U, V with U ⊆ Q × Y and V ⊆ Q × Y,

    U = V  ⇔  ∀ x,y ( (∃ q ((x,q) ∈ P ∧ (q,y) ∈ U))
                     ⇔ (∃ q ((x,q) ∈ P ∧ (q,y) ∈ V)) ).

Equality gives agreement by substitution. For the reverse implication, fix
q ∈ Q and y ∈ Y. Surjectivity gives x with (x,q) ∈ P. For either relation,
single-valuedness forces every intermediate object at x to equal q, and q
itself witnesses the test for each entry at (q,y). Thus [the rows agree](src/surjection_cancellation.miz#L75-L128).
The bounds account for every member, so extensionality gives equality.
Neither U nor V needs to be total or single-valued.

## SurjectionFibers

[Exact statement](src/surjection_fibers.miz#L24-L49).
Define the [pointwise relation](src/surjection_fibers.miz#L5-L10)
E(x,y) by ∃ t (t ∈ Q ∧ (x,t) ∈ P ∧ (y,t) ∈ P). For all objects x, y, z, q, r,

    E(x,y) ⇒ x ∈ A ∧ y ∈ A
    E(x,x) ⇔ x ∈ A
    E(x,y) ⇔ E(y,x)
    E(x,y) ∧ E(y,z) ⇒ E(x,z)
    (x,q) ∈ P ∧ (y,r) ∈ P ⇒ (q = r ⇔ E(x,y)).

The product bound puts both inputs in A. Totality supplies a diagonal
witness. Reversing the inputs preserves the witness. In a chain the
two witnesses agree by single-valuedness at y. For the [last equivalence](src/surjection_fibers.miz#L145-L184),
equal outputs give a common witness in Q. Conversely, the shared output
equals r at y and hence also occurs at x, where it equals q.
If A or Q is empty, both are empty by totality and surjectivity, and the
product bounds force P, U and V to be empty.

## Individual comparison evidence

Base parent `76de6d0ccaae357f06f41bfbf690361f5b7c553b`. The executable's
embedded checkout was clean at `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
ELF build ID `70ab2d00e6d30c48ab3fd6327c20e947309faa63` and SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`
match the [existing comparison record](partition_projection.md#comparison-evidence).
The binary hash was checked before each invocation and again after the last.

Four invocations, each in a fresh directory with one new theorem and the
six shared files below. Each produced one JSON line and empty stderr.
The table names the working directories under `/tmp/base31-surjection.mLamKIhT`.
The exact command in each was

```sh
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 taskset -c 5 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

| Directory | Exit | stdout bytes | Wall seconds | Peak RSS KiB |
| --- | ---: | ---: | ---: | ---: |
| `cancellation` | 1 | 146 | 0.44 | 35456 |
| `cancellation-correction1` | 0 | 93 | 0.48 | 35460 |
| `fibers` | 1 | 140 | 0.49 | 35460 |
| `fibers-correction1` | 0 | 93 | 0.52 | 35460 |

Neither initial diagnostic identified a step. The cancellation correction
specialized row recovery at a fixed preimage. The fiber correction made
product membership and single-valuedness explicit at the relevant edges.
The following records are in table order.

```jsonl
{"command":"check","error":"base: surjection_cancellation: kernel.theorem.unproved","kind":"command_finished","schema_version":1,"success":false}
{"command":"check","error":null,"kind":"command_finished","schema_version":1,"success":true}
{"command":"check","error":"base: surjection_fibers: kernel.theorem.unproved","kind":"command_finished","schema_version":1,"success":false}
{"command":"check","error":null,"kind":"command_finished","schema_version":1,"success":true}
```

SHA-256 values follow. The statements from the theorem header up to
but excluding the proof line were byte-identical across each correction.
All input hashes matched before and after each invocation.

```text
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
6af1b7400cfaaa41ff02351ec0875625669d7db22cf07413a796d9116871049f  cancellation/foundation/src/surjection_cancellation.miz
8e86476c951f4face0080637fce090cadd97a8d1cea4c62ea8aaafaaffd6a0d0  cancellation statement
0c677babd0b0d9fb64572f426c53d86c8141c44dc3254dde466930d7949ca4ec  cancellation/stdout
37e3f75c7bbe6eca4c6212895b70e2ce77d4f67c095de29a65d49718b4412378  cancellation-correction1/foundation/src/surjection_cancellation.miz
8e86476c951f4face0080637fce090cadd97a8d1cea4c62ea8aaafaaffd6a0d0  cancellation-correction1 statement
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  cancellation-correction1/stdout
4ff61c57bc0128e7663d626cc10330081de441d0ea6961b391348c48e067edd6  fibers/foundation/src/surjection_fibers.miz
96a1b1002a6cc45440b3e607beddafe6779e5e8d021f769cdc55361d9b8a86d2  fibers statement
f9cdc7061e2853f361d174d1cdf446e3acf5529d9d6bfc90ce3ffb822dfff6bd  fibers/stdout
183a188338985295e40ee22554540aa4e621623da7f95d3bc57c3edbaf8c9d0f  fibers-correction1/foundation/src/surjection_fibers.miz
96a1b1002a6cc45440b3e607beddafe6779e5e8d021f769cdc55361d9b8a86d2  fibers-correction1 statement
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  fibers-correction1/stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  all stderr
```

Raw inputs, commands, exit codes, output streams, hashes and resource logs
are preserved locally in `/tmp/base31-surjection.mLamKIhT/comparisons.tar.gz`
(SHA-256 `efbf15a3219af92bc7b84f8601fd306a499fcd980d7115d2e3532cbededf4d96`).
Only the two successful sources are included in the package. No previous
theorem was run and no combined package check was made.
