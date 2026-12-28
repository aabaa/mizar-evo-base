# Universal preimage of a bounded relation

[BoundedUniversalPreimage](src/bounded_universal_preimage.miz#L19-L27)
passed its first isolated comparison. This original Base result has no
declaration admission, independent certification or coverage credit.

For R ⊆ X × Y and B ⊆ Y there is a unique P ⊆ X satisfying, for every object x,

    x ∈ P  ⇔  x ∈ X ∧ ∀ y ((x,y) ∈ R ⇒ y ∈ B).

The [private cut](src/bounded_universal_preimage.miz#L5-L17) uses
[Separation](interface.json#L19) on X with the displayed universal
condition. For fixed R and B the partial identity on qualifying objects
is functional by equality. The [proof](src/bounded_universal_preimage.miz#L33-L44)
unfolds the subset definition for the bound. Any set U with the same
law agrees with the cut on every object, hence equals it by extensionality.
The construction retains both supplied bounds and needs neither for
Separation itself.

An empty row at x ∈ X qualifies even for B = ∅. Outside X the
product bound forces every row to be empty, so dropping x ∈ X would
incorrectly admit every such object. A row meeting both B and Y ∖ B
fails the universal test. The existential tests in [#36](bounded_preimage.md)
and [#37](bounded_preimage_operations.md) give the opposite answers in
these two row cases. No totality or single-valuedness is required.
ER603 concerns a least reflexive extension on a square and remains stopped.

## Isolated comparison

Base parent `767b876ca8dbafc1d7011dd545b540d615730ded`. Before and after
the call, the comparator checkout was clean at
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. The ELF build ID
`70ab2d00e6d30c48ab3fd6327c20e947309faa63` and SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`
matched the [prior record](bounded_preimage_operations.md#isolated-comparison-evidence).
All input hashes remained unchanged.

One fresh package contained the six shared inputs and this module alone.
No prior proof or trace was run. The command in
`/tmp/base-es-universal.ZNLffvIa/initial` was

```sh
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 CARGO_TARGET_DIR=/tmp/base-es-universal.ZNLffvIa/initial/target RAYON_NUM_THREADS=1 OMP_NUM_THREADS=1 taskset -c 8 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

Exit 0 with one 93-byte JSON success line and empty stderr. CPU time
was 0.19 s user and 0.20 s system, wall time 0.40 s and peak RSS
35,460 KiB. There were no failures or corrections.

The local archive `/tmp/base-es-universal.ZNLffvIa/comparison.tar.gz`
contains the inputs, statement (lines 19–27 including the final LF),
command, raw streams, exit, resource log, identity checks and manifest.

### SHA-256

```text
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
9fab0f3b9b49ef931e144a0aa6e46fdc657218b77f29eca99b012472b8d8d70d  foundation/src/bounded_universal_preimage.miz
59955e33e5edf07c9f947df56b625ff28b633547a6c7215224d9db08c9434355  statement
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  stderr
91a31fc8d8b2987bf79d5ab7e42cfac523733453a9e156844bcbf3c80e2e2312  usage
9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa  exit
af3b3be9d3d98e6fa3faf9f9616e6095c92d74696622a8c5cc2098b93f779ce9  manifest.sha256
baa34d2968050357c39ab1761c1877771fe74c4b8ead1891f548a54c3b5da9cc  comparison.tar.gz
```
