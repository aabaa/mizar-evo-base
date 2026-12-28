# Exact preimages and composition

**Comparison.** Both original Base theorems passed separately on their
first proof correction. **Formal acceptance.** Declaration admission and
independent certification remain open. There is no combined package
result, pin change, qualification or MML credit.

## A preimage determined on all objects

[BoundedRelationPreimage](src/bounded_relation_preimage.miz#L24-L31)
takes R ⊆ A × B and T ⊆ B. Write R(x,y) for membership of the
[ordered pair](src/relations.miz#L14-L18) in R. It constructs P ⊆ A with

    ∀ x object, x ∈ P  ⇔  ∃ y object, y ∈ T ∧ R(x,y).

Every set U satisfying this law equals P. U needs no prior bound.
R can be partial or multivalued. In particular, a row with one value in
T and one outside T qualifies.

The [cut](src/bounded_relation_preimage.miz#L5-L16) separates inside A.
The product bound puts the [first coordinate of every witness](src/bounded_relation_preimage.miz#L48-L67)
in A, so the displayed law holds even outside A. Comparing both tests at
each object gives [uniqueness by extensionality](src/bounded_relation_preimage.miz#L69-L93).
Both modules use the [existing Separation derivation](interface.json#L19).
For fixed parameters, the partial identity on qualifying objects is
functional by equality. Extensionality determines the resulting cut.

## Preimage along a supplied composite

[CompositePreimage](src/composite_preimage.miz#L40-L56) takes F ⊆ A × B
and G ⊆ B × C, each total on its source and single-valued on all objects.
The supplied set H has exactly the following membership law, with all
coordinates ranging over objects.

    p ∈ H  ⇔  ∃ x,c ( (∃ b (F(x,b) ∧ G(b,c))) ∧ p = (x,c) )

This is the all-object clause of Base #21 `BoundedComposition` at
`2b39c6a04ee95147f428658f637aad7dbd0ebdf4`, lines 37–40 of
`bounded_composition.miz`. Its first graph bound is already present.
No existence proof for H is imported or repeated. Pair injectivity
gives [the edge test](src/composite_preimage.miz#L130-L139).

For every T ⊆ C the proof constructs three cuts, each with the exact
membership law above for its own graph and target, and proves **R = P**.

    Q = G⁻¹[T] ⊆ B     P = F⁻¹[Q] ⊆ A     R = H⁻¹[T] ⊆ A

The [two product bounds](src/composite_preimage.miz#L78-L127) justify the
tests for Q and P. An H edge to c ∈ T [supplies a middle object](src/composite_preimage.miz#L144-L204)
b with F(x,b) and G(b,c). Then c witnesses b ∈ Q, and b witnesses
x ∈ P. The local singleton test b ∈ {b} holds for every object.
Conversely, [follow the F edge to b ∈ Q](src/composite_preimage.miz#L207-L265),
then a G edge to c ∈ T. The same b witnesses H(x,c).
[Extensionality](src/composite_preimage.miz#L269-L299) identifies the two
cuts in A. Since P already has the full test on all objects, so does R.
The proof uses only the bounds and H law. Totality and single-valuedness
are retained for the stated maps. Empty T gives three empty sets.

## Scope relative to earlier work

The [#31 complement](image_preimage.md) and [#32 intersection](saturated_subsets.md)
use surjections. [#33](family_uniqueness.md) compares supplied families.
[#34](transversal_lift.md) lifts a selected part of one fiber through
surjections. Here the first result determines a single subset for an
arbitrary bounded relation. The second takes any target subset and
compares two independently constructed subsets along successive maps.

Neither theorem compares orders, recovers a target by direct image,
or takes an image of an intersection. The [order](equal_fiber_order.md),
[factorization](partition_constant_factorization.md) and
[projection composition](partition_fiber_inclusion.md) stops stand.
EQREL_1 T46 asks for an image bound from a preimage containment.
T57 gives a one-way singleton fiber inclusion for an expanded path.
Neither claim is used or repeated here.

## Isolated comparison evidence

Base parent `7615742fc8f8470f9cf36c581d4bafb201303a37`. The comparator's
embedded checkout was clean at `b909a5faba5cb31877c17e0d6f6359db3972eb55`
before and after. ELF build ID `70ab2d00e6d30c48ab3fd6327c20e947309faa63`
and SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`
matched the [previous record](bounded_row_family.md). Binary and input
hashes were checked before and after each invocation.

Four invocations, one new theorem per fresh directory under
`/tmp/base34-preimage.Zkj4S3s2`. Only the six shared files below accompanied
each candidate. No earlier test, proof trace or theorem module was run.
The exact command in each directory was

```sh
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 taskset -c 9 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

| Directory | Exit | Stdout bytes | Wall s | Peak RSS KiB | Result |
| --- | ---: | ---: | ---: | ---: | --- |
| relation | 1 | 148 | 0.38 | 35464 | `kernel.theorem.unproved` |
| relation-correction1 | 0 | 93 | 0.43 | 35460 | success |
| composite | 1 | 141 | 0.53 | 35460 | `kernel.theorem.unproved` |
| composite-correction1 | 0 | 93 | 0.60 | 35460 | success |

Each run emitted one JSON line and zero stderr bytes. Neither failure
identified a step. The relation correction expanded the pointwise
comparison with U. The composite correction specialized the map laws
at each input and made witness elimination and membership agreement
explicit. Each statement from the theorem line up to the line before
`proof`, including its final LF, remained byte-identical.

### SHA-256

```text
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
815e37a11d56770125ce17eddd47fb357d21c199fd3ba545b353705893921c6a  relation statement
0980d7ff7ed50073171fca8ed6531a9cdf2940bcac4a1027d842c755cdf75cff  composite statement
63023ea4ff41ca5567c25874cd65adc4ea929b46d10532e2ac40f95615491155  relation / bounded_relation_preimage.miz
03335245376da98a91176cdf55e7239dd4455ca10673fc46dfca20ae5d1068d9  relation-correction1 / bounded_relation_preimage.miz
6165137b2f324cadc2568bd0ae45683d19cd24d7b7449934d9a86ddcd91a14c1  composite / composite_preimage.miz
199d93f087b2136a1d469f9c3df61c42e11b303b8f37de25a42ab9c3b4f36205  composite-correction1 / composite_preimage.miz
91e28aa78ae29969b3eb6243bbda306e0cd34628f9860b38c9a8b060db48bbbf  relation/stdout
bec6bd5abdbc0f03737e104745b026e22d3c6dc4316968817a655a2f36c4557f  composite/stdout
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  both corrections/stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  all stderr
```

The local archive `/tmp/base34-preimage.Zkj4S3s2/comparisons.tar.gz`
contains all four inputs, statements, commands, exit codes, raw streams,
resource logs, identity checks and manifests. Its SHA-256 is
`2e7cec67615868228fb6bae92e008c445b6f8cf03209ac13cc8080e8d396ce19`.
