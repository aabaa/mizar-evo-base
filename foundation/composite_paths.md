# Fibers of a supplied composite graph

**Comparison.** Two original Base results passed separately on their first
attempts. [CompositeImage](src/composite_image.miz#L41-L56) tests whether a
target is reached. [CompositePathUniqueness](src/composite_path_uniqueness.miz#L56-L73)
tests whether it has at most one preimage. The construction and two direct
preservation statements stopped. Only the two passing sources are packaged.

**Formal acceptance.** Declaration admission and independent certification
remain open. No combined package check, pin change, qualification, proof
trace reuse or MML credit is claimed.

## What the comparisons establish

Write F(x,b) for membership of the [ordered pair](src/relations.miz#L14-L18)
in F. For F from A to B and G from B to C, each graph lies in its indicated
product, every input has an output in the target, and two outputs at the
same input agree. All coordinates are objects. Both theorems take a set H
satisfying just this law for **every object** p, excluding nonpair entries.

    p ∈ H  ⇔  ∃ x,z (p = (x,z) ∧ ∃ b (F(x,b) ∧ G(b,z)))

For any object z, consider the inputs x ∈ A with H(x,z) and the paths
(x,b) ∈ A × B with F(x,b) and G(b,z). Both tests apply outside C as well.

* **Existence.** An input exists iff some b ∈ B with G(b,z) has a
  preimage in A under F. The [forward proof](src/composite_image.miz#L92-L143)
  uses totality to obtain an F-value in B. Single-valuedness identifies
  it with the intermediate witness given by H. [Conversely](src/composite_image.miz#L146-L187),
  that b witnesses the path from its preimage.
* **Uniqueness.** Any two inputs agree iff any two paths agree in **both**
  coordinates. [At an F-edge](src/composite_path_uniqueness.miz#L98-L133),
  pair injectivity and the exact law give H(x,z) iff G(b,z). Thus
  [equal starts force equal middle values](src/composite_path_uniqueness.miz#L135-L188).
  [In reverse](src/composite_path_uniqueness.miz#L190-L266), totality of F
  supplies both intermediate values in B for path comparison.

Neither theorem requires F or G to be injective or onto. For example,
take F(p) = b and F(q) = d with B = {b,d,e}. Let G(b) = G(e) = r and
G(d) = s with C = {r,s}, using distinct labels. Exactly one path reaches
each target, even though F misses e and G identifies b and e. Changing
G(d) to r gives two paths to r and none to s. The uniqueness test still
holds at s. If A is empty, every target has this last behavior.

### Mathematical consequences

The following reasoning explains the connection to bijections. The
comparator checked the two tests above separately.

The graph bounds and the exact law put H inside A × C. For x ∈ A,
follow the unique F-value and then the unique G-value. This gives an
H-output, and every path from x has the same intermediate and final
values. Hence H is a total function. It is bijective exactly when each
z ∈ C has one path. Surjectivity of both maps supplies a path by lifting
z twice. Injectivity of G identifies the middle values of two paths
ending at z, then injectivity of F identifies the starts. In particular
two bijections give a bijection. No choice of a family of witnesses is
required. An empty C forces B and A empty by the two totality clauses.

## Comparison boundaries

Base #15 (`e419910`) tests a supplied composition, constructs one fiber
and proves uniqueness. Base #19 (`c0f31c2`) tests functionality of a
two-edge set. The stopped two-edge composition criterion concerns when
two specified pairs exhaust all paths. Base #21
(`2b39c6a04ee95147f428658f637aad7dbd0ebdf4`, `BoundedComposition`)
uses A × graph_range(G) for an arbitrary second relation. Its conclusion
does not give total rows on A. The [factorization](partition_constant_factorization.md)
and [projection compatibility](partition_fiber_inclusion.md) stops ask
for a factor through blocks or identification of a coarse projection.
The [transversal test](transversal_lift.md) uses two surjections and a
selected middle subset without a third graph.

In the local MML records, RELAT_1 D8 and T28 (`6eb153d`) concern relation
composition and range equality under coverage of the second domain.
The T34 stop concerns difference of composites. FUNCT_1 A124 concerns
Function-like closure for possibly partial inputs. EQREL_1 T57
(`ed34ce8`) gives a fiber inclusion without H. Here the two tests
distinguish zero, one and multiple paths for each z even when F misses
some inputs of G. No prior theorem or stopped input was run.

### Statements stopped in this comparison

1. **TotalComposition** asked for existence of H under the two map
   hypotheses alone, with the all-object law above, H ⊆ A × C, totality
   into C, unrestricted single-valuedness and, for every F(x,b) and
   every z, H(x,z) iff G(b,z). The intended witness uses Base #21's
   private path cut on [A × C](src/relations.miz#L20-L25). Both bounds
   put the endpoints of every path in that product. The [Separation
   derivation](interface.json#L19) uses the partial identity on qualifying
   pairs. Extensionality determines the cut. The correction isolated row
   agreement and gave explicit output witnesses.
2. **CompositionInjectivity** took the two maps and exact H. It required
   injectivity of H to imply injectivity of F, and injectivity of F and
   G together to imply injectivity of H, with unrestricted pair tests.
   A common F-value in B extends along G by totality. The correction
   handled the two path witnesses separately to prove preservation.
3. **CompositionSurjectivity** took the two maps, their surjectivity and
   exact H. It required an x ∈ A with H(x,z) for each z ∈ C. The correction
   separated the middle witness from membership of the endpoint pair.

Each first correction preserved the statement byte for byte and repeated
`kernel.theorem.unproved`. No failing step was identified. Each branch
stopped there. No direct bijection preservation check was made.

## Isolated comparison record

Base parent `7615742fc8f8470f9cf36c581d4bafb201303a37`, tree
`4553211d49798934576d226282464cda25228de0`. The comparator's embedded
checkout was clean at `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
ELF build ID `70ab2d00e6d30c48ab3fd6327c20e947309faa63` and SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`
matched the [previous record](bounded_row_family.md#isolated-comparison-record).

Eight invocations on 2026-12-28, one new theorem per fresh directory
under `/tmp/base34-composition.GxfBn8Tj`. Only the six shared inputs
listed below accompanied each candidate. The binary and input digests
matched before and after each call. Each call emitted one JSON record
and zero bytes on stderr. The command in each directory was

```sh
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 taskset -c 8 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

| Directory | Exit | stdout bytes | Wall seconds | Peak RSS KiB |
| --- | ---: | ---: | ---: | ---: |
| construction | 1 | 140 | 0.54 | 35456 |
| construction-correction1 | 1 | 140 | 0.56 | 35464 |
| injectivity | 1 | 146 | 0.48 | 35456 |
| injectivity-correction1 | 1 | 146 | 0.50 | 35456 |
| surjectivity | 1 | 147 | 0.42 | 35464 |
| surjectivity-correction1 | 1 | 147 | 0.43 | 35456 |
| image | 0 | 93 | 0.51 | 35460 |
| uniqueness | 0 | 93 | 0.57 | 35456 |

The local archive `/tmp/base34-composition.GxfBn8Tj/comparisons.tar.gz`
contains all eight input trees, statements, commands, UTC times, exits,
raw streams, resource logs and manifests. Its SHA-256 is
`046dc1bd0723318287cc6e2ae690b39905387c6e97c292595932f59ee047f5e4`.
The following SHA-256 values include the final LF for each statement,
from the theorem line up to the line before `proof`.

```text
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz

19adb206bf4f7376ebad95f9958d3ad6b4a5313fe01aa2bf609d7c9d1b597521  construction/foundation/src/total_composition.miz
d32c2c6d1882e5dc4d17c39e0548bf541374fd0503aa764eea7ee2eb614eead2  construction-correction1/foundation/src/total_composition.miz
21d813d4fe3e38d27c0afd316fcab2a864cfc6c17effb9e0a3e0d174975f85f9  injectivity/foundation/src/composition_injectivity.miz
8ba473bf6afe6360d8bf3e5d3f1bd15b4a609cfe75248e2278cf69953d8f1783  injectivity-correction1/foundation/src/composition_injectivity.miz
5e6bba31a3638ecbc2a8416f133c638783c399500015f470989d08759f6d80fd  surjectivity/foundation/src/composition_surjectivity.miz
3f2589661c009360f1476f00c0dae60f50bcedbae1163e68d5e26b66c4a51dd9  surjectivity-correction1/foundation/src/composition_surjectivity.miz
c16455d3aee5887dfc0a276dd49bfe6fc86cba403562c7df3737ddfc72d23d69  image/foundation/src/composite_image.miz
88d606cf309fb234de2707f3e21fb115c496ca4392178c3360066f690d8d7b7e  uniqueness/foundation/src/composite_path_uniqueness.miz

0edb9dd6eb93e0d426b6c371507b59276408c0f632b2853726b1172fa5848b26  construction statement
91a0626877c7f2d4f8a7bef53bd4eec22e7e97de899a36a9c009aec1013425f9  injectivity statement
2487d56677c28fd96c62ca6d994a4fcedfbc67efce1d6cb034f983722875a7fa  surjectivity statement
3c67045dd9b831975da4fc04eddcb6e4bd7ee0a6fa1d12e19e40e509aa6a52a5  image statement
13890b87dfeb7789b385f2acd886c9da10b5c674fb2f209125566a913e6d6807  uniqueness statement

626ad5f2f63fb080bb0ec6117f346eb22f5c85c4c41efc53b850408f3b6236e1  construction and correction1 stdout
ec65c3c845d52d4299c8a6c603b36334373ccf3b0dc82e07ec000164987a25cd  injectivity and correction1 stdout
b5b5f90c7ed9580626ab67505038c5cd9575b9343a7285f9e59e97702f23bd54  surjectivity and correction1 stdout
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  image and uniqueness stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  all stderr
```
