# Inclusion across equal fibers

**Comparison.** [EqualFiberSubsetOrder](src/equal_fiber_order.miz#L45-L72)
passed in isolation. It constructs both target subsets and proves that
inclusion is preserved and reflected. The two round trips and the separate
inverse-image theorem stopped in comparison. Only the successful source is
in the package.

**Formal status.** Declaration admission and independent certification
remain open. No pin change, combined check or coverage claim.

## Exact hypotheses and result

The [graph and fiber conditions](src/equal_fiber_order.miz#L46-L63) match
[EqualFiberSubsetCorrespondence](src/equal_fiber_subsets.miz#L53-L70)
byte for byte. For sets A, B, C, F, G, require the following for each
(R,D) in {(F,B), (G,C)}. Lowercase variables range over objects and
(x,y) denotes [ordered_pair](src/relations.miz#L14-L18).

    R ⊆ A × D
    ∀ x ∈ A, ∃ y ∈ D, (x,y) ∈ R
    ∀ x,y,z, (x,y) ∈ R ∧ (x,z) ∈ R ⇒ y = z
    ∀ y ∈ D, ∃ x ∈ A, (x,y) ∈ R

The remaining condition compares the supplied rows.

    ∀ x,u,b,d,c,e, x ∈ A ∧ u ∈ A ∧ (x,b) ∈ F ∧ (u,d) ∈ F
                     ∧ (x,c) ∈ G ∧ (u,e) ∈ G ⇒ (b = d ⇔ c = e)

Write H(R,S,x) for ∃ b ∈ S, (x,b) ∈ R. For every S,T ⊆ B the theorem
produces U,V ⊆ C with these laws for every object c.

    c ∈ U ⇔ c ∈ C ∧ ∃ x ∈ A, (x,c) ∈ G ∧ H(F,S,x)
    c ∈ V ⇔ c ∈ C ∧ ∃ x ∈ A, (x,c) ∈ G ∧ H(F,T,x)
    S ⊆ T ⇔ U ⊆ V

The [two selections](src/equal_fiber_order.miz#L31-L43) use Separation
on C as in the [Base derivation](interface.json#L19). Extensionality makes
each selection unique. For [preservation](src/equal_fiber_order.miz#L113-L189)
the witnesses x and b for c ∈ U also work for V because b ∈ S implies b ∈ T.
For [reflection](src/equal_fiber_order.miz#L191-L291), take b ∈ S.
Surjectivity of F gives x ∈ A over b. Totality of G gives c ∈ C at x.
Then c ∈ U ⊆ V. A witness u for c ∈ V has an F-output d ∈ T. Applying
the fiber condition at x,u,b,d,c,c gives b = d, hence b ∈ T.
If A is empty both targets are empty by surjectivity. No nonempty set,
choice of representatives or factor map is required.

## Relationship to prior results and stopped goals

The [prior correspondence](image_preimage.md#equal-fibers) treats one
subset. It proves agreement of the two inverse images on A and uniqueness
among subsets with that agreement. The present proof compares two exact
selections directly. [Cancellation and fibers](surjection_fibers.md)
compare relations or individual inputs, [relative complements](image_preimage.md#relative-complements)
compare a subset with its complement, and [partition fiber inclusion](partition_fiber_inclusion.md)
compares blocks. No prior theorem or proof trace was imported or run.

The following arguments explain the two stopped statements mathematically.
Neither received a successful comparison.

* **EqualFiberSubsetRoundTrips.** Write L(S) for the selection U above and
  M(U) for the selection with (B,F) and (C,G) exchanged. For every S ⊆ B
  the goal requires U = L(S) ⊆ C, S = M(U) and H(F,S,x) ⇔ H(G,U,x)
  for every x ∈ A. It also requires the reverse starting from every U ⊆ C.
  The exchanged graph conditions are identical after renaming, and the
  six-object condition reverses an equivalence. Thus the prior correspondence
  applies in each orientation. S and M(L(S)) have the same F-test as the
  G-test of L(S), so uniqueness in the exchanged orientation identifies
  them. Likewise L(M(U)) = U by uniqueness in the original orientation.
* **SurjectionPreimageOrder.** Under the four graph conditions for (R,B)
  alone, for all S,T ⊆ B the goal is S ⊆ T iff H(R,S,x) implies H(R,T,x)
  for every x ∈ A, and S = T iff the tests agree for every x ∈ A.
  Inclusion keeps the same witness. Conversely, for y ∈ S choose x ∈ A
  over y by surjectivity. The implication supplies z ∈ T at x. Single-valuedness
  gives z = y. Applying reflection in both directions gives equality by
  extensionality, and equality gives agreement by substitution.

## Isolated comparison evidence

Base parent `7856854d9359877789a7b32e38ea76747c484ef1`. The checkout
identified in the executable was clean at
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. ELF build ID
`70ab2d00e6d30c48ab3fd6327c20e947309faa63` and SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`
match the [comparison record](surjection_fibers.md#individual-comparison-evidence).
The binary hash matched before and after each invocation.

Six invocations, each with one new theorem and six unchanged package and
definition files in a fresh directory under `/tmp/base32-fiber-order.mRmGEZiC`.
Each produced one JSON line and empty stderr. The exact command ran once
per directory on CPU 6 with 55 CPU seconds, 59 wall seconds and 2 GiB of
address space.

```sh
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 taskset -c 6 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

| Directory | Exit | stdout bytes | Wall s | Peak RSS KiB |
| --- | ---: | ---: | ---: | ---: |
| preimage | 1 | 148 | 0.44 | 35456 |
| preimage-correction1 | 1 | 148 | 0.47 | 35452 |
| order | 1 | 140 | 0.54 | 35464 |
| order-correction1 | 0 | 93 | 0.60 | 35460 |
| round-trips | 1 | 146 | 0.66 | 37724 |
| round-trips-correction1 | 1 | 146 | 0.72 | 40060 |

Every exit 1 reported `kernel.theorem.unproved` without a step location.
The preimage correction made the witness and both row tests explicit.
The order correction specialized the inclusions and separated the two
target bounds and existential witnesses. The round-trip correction named
the return witness condition and separated the two directions of each
row test. Both repeated diagnostics ended their branches immediately.

All inputs matched after comparison. Statement hashes include the theorem
line through the opening `proof` line with its LF. Each pair of statements
was byte-identical. SHA-256 values follow.

```text
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
ebbe6cdd85e054d4700433da752973854827481538e404e756e45aefd8bc24cd  preimage statement
9602b525cf523a0cf930440a4b7047f138a6360910b1db6d8324f9748a2c8944  preimage/foundation/src/surjection_preimage_order.miz
0cb826a00d9b3ee07545a7714941eae3332ca507a8322abedb13bb25e5ccd537  preimage/stdout
fc472c6f17949b5c43a0855fe8180a3d490800a8ec6f48e6fb3c871871fd42eb  preimage-correction1/foundation/src/surjection_preimage_order.miz
0cb826a00d9b3ee07545a7714941eae3332ca507a8322abedb13bb25e5ccd537  preimage-correction1/stdout
716f228eaf49922dd93c9b459fccead8a4f9fa5dfff1ffeadcd492ade61ec911  order statement
bc206cd121306d0ed13c36cd773e646852984d103eedb29b92e24408289cca12  order/foundation/src/equal_fiber_order.miz
bb93a6a7feb68c7b0b7c04514202854570212640c2f7cbba2e2feea73a37ed3d  order/stdout
adc46b3a8b21c0d7076d79578f70b6a44d7ded3ce6683baa7171bfea4d3ffa88  order-correction1/foundation/src/equal_fiber_order.miz
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  order-correction1/stdout
8b5fb5d0215a9ae04488f26f53b81ab4ae1bf07ba778cad095e6260f46db5979  round-trips statement
ab16c42045d9fd76870a1907aeecede770c61b4c2d734f0bea16c69ad22c09fd  round-trips/foundation/src/equal_fiber_round_trips.miz
6faf7b13d5d531981807ca071cc53c8fae33ac837f1e9c22d94289eb9f6bafef  round-trips/stdout
f72311b8ab08cecbfe3e61a242fce655930376860f4dbd71e00a8a55032ade7f  round-trips-correction1/foundation/src/equal_fiber_round_trips.miz
6faf7b13d5d531981807ca071cc53c8fae33ac837f1e9c22d94289eb9f6bafef  round-trips-correction1/stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  all stderr
```

The local archive `/tmp/base32-fiber-order.mRmGEZiC/comparisons.tar.gz`
(SHA-256 `36b07031da27402a3c6b182598a611f448541a49c096953eb21238ae12bcee84`)
preserves the original and corrected sources, statements, commands, exit
codes, raw streams, hash manifests and resource logs.
