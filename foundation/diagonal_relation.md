# Diagonal relation and supplied composite units

**Comparison.** [DiagonalRelation](src/diagonal_relation.miz#L25-L32) passed
on its first attempt. The two-sided unit theorem stopped after the first
correction repeated `kernel.theorem.unproved`. Only the diagonal module
is included in Base.

**Formal acceptance.** Declaration admission and independent certification
remain open. These isolated comparisons give no combined package result,
pin change, qualification or MML credit.

## Construction

For any set A, including the empty set, the [private cut](src/diagonal_relation.miz#L5-L17)
separates inside the existing product A × A. Its exact law is

    p ∈ I  ⇔  ∃ x (x ∈ A ∧ p = (x,x)).

Here and below, coordinates and p range over all objects. In the
[Separation argument](interface.json#L19), the partial identity on
qualifying members of the square is functional by equality. Taking x
for [both coordinates](src/diagonal_relation.miz#L43-L60) puts each
qualifying pair in the square, so the bound loses no witness.
[Pair injectivity](interface.json#L8) yields (x,y) ∈ I iff x ∈ A and x = y.
[Extensionality](src/diagonal_relation.miz#L72-L97) gives uniqueness even
for a competing set with no prior bound. Testing only pairs would allow
extra nonpairs.

### Prior statements

The local Base headers and stop records distinguish the following results.

* [MembershipEquivalence](src/membership_equivalence.miz#L13-L31) includes
  the diagonal but also relates distinct points with the same membership
  status. [PartitionEquivalence](src/partition_equivalence.miz) uses a
  supplied partition. Neither constructs just the loops from A alone.
* The rectangle laws (`b9b40e8`), column test (`0ea7c0c`) and Base #15
  (`e419910`) restrict or exchange edges, compare supplied inverses or
  composites, or test a path or fiber. Base #19 tests two specified edges.
  The two-edge composition stop concerns when such edges exhaust all paths.
* [Base #21](bounded_preimage.md#preimage-along-a-supplied-composite)
  (`2b39c6a`) constructs a composite. Base #36 compares [preimages](bounded_preimage.md)
  and [paths](composite_paths.md). Its construction and direct preservation
  stops and the #574 associativity and reversal stops remain untouched.

## CompositeUnits · stopped

The two clauses quantify their supplied graphs separately. Neither
requires the opposite unit, a total row, or a single-valued relation.

```mizar
theorem CompositeUnits:
  for A, B, R being set st R c= cartesian_product(A,B) holds
    (for I, H being set st
      (for p being object holds (p in I iff
        (ex t being object st t in A & p = ordered_pair(t,t)))) &
      (for p being object holds (p in H iff
        (ex x, z being object st
          (ex y being object st ordered_pair(x,y) in I & ordered_pair(y,z) in R) &
          p = ordered_pair(x,z)))) holds H = R) &
    (for J, K being set st
      (for p being object holds (p in J iff
        (ex t being object st t in B & p = ordered_pair(t,t)))) &
      (for p being object holds (p in K iff
        (ex x, z being object st
          (ex y being object st ordered_pair(x,y) in R & ordered_pair(y,z) in J) &
          p = ordered_pair(x,z)))) holds K = R)
```

**Mathematical argument only.** For p ∈ H, the first edge lies in I,
so pair injectivity forces x = y. Substitution in the second edge gives
p ∈ R. For p ∈ K, the edge in J forces y = z, giving p ∈ R from the
first edge. Conversely, every p ∈ R is (x,z) with x ∈ A and z ∈ B by
the product bound. Use y = x with the loop in I to witness p ∈ H, or
y = z with the loop in J to witness p ∈ K, under the respective laws.
Extensionality gives each equality.

The correction named the path entry and made elimination of its endpoints
and middle witness explicit. Local singleton memberships hold for every
object. The statement stayed byte-identical. Neither diagnostic located
a failing step. No further unit comparison was run.

## Isolated evidence

Base parent `0d82903a376c94240a7d4e94b98809c341434107`. The comparator's
embedded checkout was clean at `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
ELF build ID `70ab2d00e6d30c48ab3fd6327c20e947309faa63` and SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`
matched [Base #36](composite_paths.md#isolated-comparison-record).
The checkout, binary and inputs were checked before and after each call.

Three fresh directories on 2026-12-29 JST, each with one candidate and
the six shared inputs below. No earlier test or proof trace was replayed.
Each invocation emitted one JSON line and zero stderr bytes.

```sh
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 taskset -c 8 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

| Directory | Exit | Stdout bytes | Wall s | Peak RSS KiB |
| --- | ---: | ---: | ---: | ---: |
| diagonal | 0 | 93 | 0.45 | 35464 |
| units | 1 | 138 | 0.51 | 35456 |
| units-correction1 | 1 | 138 | 0.55 | 35456 |

SHA-256 values follow. Statement bytes start at `theorem` and end with
the last LF before `proof`. The local archive
`/tmp/base36-unit.4qdwfon0/comparisons.tar.gz` includes the original and
corrected sources, raw streams, commands, exits, times, counts, resource
logs, identity checks and manifests.

```text
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
e61606f16293ea79f6b2991611fa3d4a9c4aa063d4ffcbbe2376a720520c0dc9  diagonal source
f8bceebaae66d0ed6c202ca80857d9a940cc53b4fedfa6180bc3f743ab74c121  units source
bbff70119a06bae4e634559bd253fc48de6c07d5293940d29e489147479809d6  units-correction1 source
3eacd05f5f82b16148e6f192abb2629e0ad73a6092925939190f5565914d15c5  diagonal statement
9593183ef65ad336a8e0abd0bda66dc096189ad2df228664b28f45d6807941fc  both units statements
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  diagonal stdout
84c5b18ff9617553d37ab2ddb094e956946346bbd6c8959443ae04d6998c5a33  both units stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  all stderr
97b653b2f8dc52fa5050cb8b2fca7e1c63cdc3d0a4fd6ad9d56e9f81045d5f8c  comparisons.tar.gz
```
