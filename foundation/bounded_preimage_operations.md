# Preimage operations for a bounded relation

**Comparison.** [BoundedPreimageOperations](src/bounded_preimage_operations.miz#L30-L41)
passed in isolation on the first proof correction. This is one original
Base theorem.

**Formal acceptance.** Declaration admission and independent certification
remain open. No combined package check, pin change or coverage claim.

## Statement

Let A, B, R be sets with R ⊆ A × B. For any set V write

    H(x,V)  ⇔  ∃ y object, y ∈ V ∧ (x,y) ∈ R.

For every S,T ⊆ B there exist P,Q ⊆ A with the following properties.
All membership tests range over every object.

* x ∈ P iff H(x,S), and x ∈ Q iff H(x,T).
* If S ⊆ T then P ⊆ Q.
* If no y belongs to S then no x belongs to P.
* For every set U satisfying ∀ y, y ∈ U ⇔ (y ∈ S ∨ y ∈ T), there
  exists a set W such that U ⊆ B, W ⊆ A, and for every x,

      x ∈ W  ⇔  H(x,U)
      x ∈ W  ⇔  (x ∈ P ∨ x ∈ Q).

The quantifier over U occurs only in the last clause. Its membership
law is supplied, its bound is proved, and no general union existence
result is required. The empty law applies to any empty target by taking
it as S. There are no nonemptiness, totality, functionality or
surjectivity conditions.

## Proof and scope

The [private cut](src/bounded_preimage_operations.miz#L5-L16) separates
the x satisfying H(x,V) inside A. For fixed parameters the partial
identity on qualifying objects is functional by equality, as in the
[Base derivation of Separation](interface.json#L19). Extensionality
determines the cut. The [product bound](src/bounded_preimage_operations.miz#L64-L97)
puts the first coordinate of every witnessing pair in A, so the cut has
the exact test even outside A.

[Monotonicity](src/bounded_preimage_operations.miz#L99-L147) keeps the
same witness y when the target grows. An [empty target](src/bounded_preimage_operations.miz#L148-L181)
rules out every such witness. For the supplied U, both operands lie in
B, so [every member of U lies in B](src/bounded_preimage_operations.miz#L183-L223).
Monotonicity puts [both cuts inside W](src/bounded_preimage_operations.miz#L225-L269).
For the [reverse inclusion](src/bounded_preimage_operations.miz#L271-L340),
a witness in U belongs to S or T. The same edge places x in P or Q.

[Base #36](bounded_preimage.md) treats one cut with uniqueness and
preimages along a supplied composite. Here the laws compare cuts for
different targets of one relation. In the archived [#32 headers](saturated_subsets.md),
`DirectImageBinaryUnion` takes S,T ⊆ A and tests outputs of a surjection.
`SaturatedSubsetClosure` combines fiber-constant source subsets.
The saturation, complement and intersection goals also assume surjections.
Neither [order reflection](equal_fiber_order.md) nor equality reflection
is claimed here. For example, an empty relation gives identical preimages
for any two targets. A row reaching two distinct objects meets both
singleton targets while missing their intersection. All prior stops stand.

## Isolated comparison evidence

Base parent `0d82903a376c94240a7d4e94b98809c341434107`. The checkout
identified in the executable was clean at
`b909a5faba5cb31877c17e0d6f6359db3972eb55` before and after each run.
ELF build ID `70ab2d00e6d30c48ab3fd6327c20e947309faa63` and SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`
matched the [prior record](bounded_preimage.md#isolated-comparison-evidence).
The executable and input hashes were verified after each run.

Two invocations, one per fresh directory under `/tmp/base-preimage-operations.s78WVNms`.
Each used the six shared inputs below and one new theorem module.
No earlier theorem module or proof trace was run. The command in each
directory was

```sh
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 taskset -c 10 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

| Directory | Exit | Stdout bytes | Wall s | Peak RSS KiB | Result |
| --- | ---: | ---: | ---: | ---: | --- |
| initial | 1 | 150 | 0.53 | 35460 | `kernel.theorem.unproved` |
| correction1 | 0 | 93 | 0.61 | 35460 | success |

Each emitted one JSON line and empty stderr. The failure identified no
step. The correction made the contradiction for an empty target explicit,
specialized the union law at each object for the three target inclusions,
and separated the witness from the cut membership inference. The statement
from `theorem` to the line before `proof`, including its final LF, was
byte-identical. Only the successful source is included in Base.

### SHA-256

The local archive `/tmp/base-preimage-operations.s78WVNms/comparisons.tar.gz`
retains both input directories, commands, statements, raw streams, exits,
resource logs, identity checks and a hash manifest. The source hashes below
are for `foundation/src/bounded_preimage_operations.miz` in each directory.

```text
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
249aa8057f1b7ebaa95925a7304c1f910905ff0ba4997d6f4f16436eddcadef3  statement
b086bde7779e5e55fe6ef67da80bdf883c078737e385191b09cda6434c857ca7  initial/foundation/src/bounded_preimage_operations.miz
12779dd1dba55a3502cdaf4226048002827df727deaf209a9334251a138e3290  correction1/foundation/src/bounded_preimage_operations.miz
6ce9f084f49fee6fb8f9e48327dcafddcb6fba1c911921053169748903a92d9b  initial/stdout
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  correction1/stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  initial/stderr
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  correction1/stderr
9448a07e7b04bce2e40d3a0b1ea58c1e19f0c2668b9048393bea9840ecbfedbc  comparisons.tar.gz
```
