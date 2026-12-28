# Saturated subsets and preimages under a supplied surjection

**Comparison.** Two independent Base results are accepted for this package. Four other goals stopped. `PreimageOrderReflection` received a genuine isolated comparison PASS but is withheld from the package and from new-result credit: independent audit found it mathematically equivalent to the 550 `SurjectionPreimageOrder` goal, which had reached STOP before the 551 invocation. The concurrent assignments started before either STOP was known, but the later invocation must not be credited or rerun. All original inputs/results are preserved.

**Formal acceptance.** Declaration admission and independent certification
remain open. No combined package check, pin change or coverage claim is
included.

## Statements and arguments

In the two included statements F ⊆ A × B is supplied. Every x ∈ A has an
output in B, any two outputs at the same input are equal, and every
b ∈ B has a preimage in A. Coordinates are objects. Write F(x) for the
unique output at x ∈ A. A subset of A is saturated if for x,u ∈ A and
b ∈ B with (x,b),(u,b) ∈ F, membership of x and u agrees.

* [SaturatedSubsetClosure](src/saturated_subset_closure.miz#L44-L63)
  takes saturated S,T ⊆ A. It constructs D = S ∖ T and U = S ∪ T,
  proves both are subsets of A and gives their membership laws on all
  objects. [The cuts](src/saturated_subset_closure.miz#L31-L42) are
  bounded by S and A respectively. The bounds on S and T ensure the
  latter cut retains every member of either set. On a common fiber,
  [both tests](src/saturated_subset_closure.miz#L104-L145) agree because
  the two input membership values agree. Thus D and U are saturated.
* [PreimageIntersection](src/preimage_intersection.miz#L24-L40)
  takes S,T ⊆ B and constructs P = F⁻¹[S] and Q = F⁻¹[T] inside A.
  It proves P ∩ Q = F⁻¹[S ∩ T] by membership on all objects, using
  [set_intersection](src/relations.miz#L1-L6). At x ∈ A, totality
  supplies an edge (x,b). Single-valuedness makes [each preimage
  test](src/preimage_intersection.miz#L73-L122) equivalent to membership
  of b in the corresponding set. Outside A both sides exclude x.

The private cuts use [bounded Separation](interface.json#L19) and
extensionality. The partial identity on qualifying objects is functional
by equality. No general union constructor is needed. The row argument
also occurs in [PreimageRelativeComplement](src/preimage_complement.miz#L74-L116)
under the same graph hypotheses. Each new module imports just the two
definition modules and proves its own steps. No factor map is assumed
or constructed. If either A or B is empty, totality and surjectivity
force both to be empty, and the subset bounds force all cuts to be empty.

## Stopped comparisons

All four used the same supplied surjection conditions. No diagnostic
identified a proof step. The statements below describe the original
goals, which remain outside the package.

* `saturation` required for every S ⊆ A a T ⊆ B with
  T = {b ∈ B | ∃ x ∈ S, (x,b) ∈ F}, and for every V ⊆ B,
  S = F⁻¹[V] iff S is saturated and V = T. The correction grouped the
  fiber guards and expanded the witness and extensionality steps.
* `complement` asked for each S ⊆ A and b ∈ B whether
  (b ∈ F[A ∖ S] iff b ∉ F[S]) is equivalent to constant membership in
  S on the fiber at b. The correction separated the tests for a split
  fiber and constant membership. Both sources lacked an explicit
  witness introduction in the structured proof.
* `intersection` asked for F[S ∩ T] = F[S] ∩ F[T] on B for saturated
  S ⊆ A and arbitrary T ⊆ A. The correction made the forward witnesses
  and common output explicit. This direct-image goal is distinct from
  the successful inverse-image result.
* `union` asked for F[S ∪ T] = F[S] ∪ F[T] on all objects for S,T ⊆ A,
  expressed by edge witnesses. The first correction introduced witnesses
  explicitly. The second proved inclusion separately for each operand
  and retained the graph guard in the local law.

Each recurring diagnostic ended its branch. For the successful closure
correction the two bounds and the two constancy deductions were separated.

## Comparison evidence

Base parent `7856854d9359877789a7b32e38ea76747c484ef1`. The comparator's
embedded checkout was clean at `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
The ELF build ID `70ab2d00e6d30c48ab3fd6327c20e947309faa63` and
SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`
matched the [existing record](image_preimage.md#isolated-comparisons).
The executable hash was checked before and after every invocation.

Thirteen fresh directories each contained the same six shared inputs
and one new theorem. Each invocation emitted one JSON line and empty
stderr. No earlier theorem module was included. The working directories
are relative to `/tmp/base32-saturated.QJFGHa74`. Each command used
CPU 7 only, 55 CPU seconds, 59 wall seconds and 2 GiB of address space.

```sh
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 taskset -c 7 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

| Directory | Exit | stdout bytes | Wall s | RSS KiB | Result |
| --- | ---: | ---: | ---: | ---: | --- |
| `saturation` | 1 | 139 | 0.52 | 35456 | `kernel.theorem.unproved` |
| `saturation-correction1` | 1 | 139 | 0.56 | 35464 | `kernel.theorem.unproved` |
| `complement` | 1 | 157 | 0.43 | 35464 | `subset.source.unsupported_or_inconsistent` |
| `complement-correction1` | 1 | 157 | 0.46 | 35452 | `subset.source.unsupported_or_inconsistent` |
| `intersection` | 1 | 151 | 0.42 | 35460 | `kernel.theorem.unproved` |
| `intersection-correction1` | 1 | 151 | 0.46 | 35460 | `kernel.theorem.unproved` |
| `union` | 1 | 159 | 0.36 | 35456 | `subset.source.unsupported_or_inconsistent` |
| `union-correction1` | 1 | 141 | 0.37 | 35460 | `kernel.theorem.unproved` |
| `union-correction2` | 1 | 141 | 0.42 | 35460 | `kernel.theorem.unproved` |
| `closure` | 1 | 147 | 0.44 | 35460 | `kernel.theorem.unproved` |
| `closure-correction1` | 0 | 93 | 0.49 | 35464 | `success` |
| `preimage` | 0 | 93 | 0.48 | 35456 | `success` |
| `order` | 0 | 93 | 0.54 | 35460 | `success` |

All SHA-256 values were checked against the retained files. The public
statement includes the theorem header through the opening `proof` line.
It was byte-identical across corrections. Candidate paths omit the
common `foundation/src/` prefix after the directory name.

```text
Shared inputs
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz

Statements
4283a3e2a78af812b97cfbf54ef2e2e3d8351c59f8eeee96058171e21a26e861  saturated_subset.miz
6ff37af0a8454a5f732748008b1c29207fd9b32eeef4353f0c42a449c44c9c49  fiber_complement.miz
64eebfed5651be60291574957ae6311ae61238b453570214c3fb9919f09f6f64  saturated_image_intersection.miz
c7171487b45197f2302efc299ca37bd830a9ca579eff33cd37ff225a538f8e97  direct_image_union.miz
3c3b20b70c054ccfd712797ad00ddc5825168862f86f7d311dcea7230c661da3  saturated_subset_closure.miz
08d3ba0306e46331054f6cd27331a45c01a941215f01873ab8b4cfedacd66097  preimage_intersection.miz
6b0896945342f1b0a1a4eff0403f3c32060f8ed9c60a03c684f9e880586bf20b  preimage_order.miz

Candidate files
6c29c7d58ef8a1e1829cbd97b322c56cff4780ab1371b0855c7769b20cad9901  saturation/saturated_subset.miz
900a1c36df3b472fb835e6ffdb56146cadf746703d558abc8e951714178a7990  saturation-correction1/saturated_subset.miz
27ea8e92c697a7e08dc77286c404584be9f8a01b42315cc84abc7422a5bd512d  complement/fiber_complement.miz
721771de4b00eeff0641a09d1f54395bf03b6e3cc96a2582371d1040c296d4c6  complement-correction1/fiber_complement.miz
e86e34cefba830fcc88130e282f3d5a9069cfc7002170316237d2caa66308957  intersection/saturated_image_intersection.miz
85f8c05f747be570de9fb4d22fa7b7095172064b7bc7185bbccbad229e2a58aa  intersection-correction1/saturated_image_intersection.miz
458a8245152178578751ede35c85924b3271893f33c3e72687146f8933216b4b  union/direct_image_union.miz
2f8c0341883a0bda5d48e62123b03a8cbf1026672adfb3a34e34d2bb0b51751c  union-correction1/direct_image_union.miz
b237357f164c5f5522e7c98030dba6b2a4a3e3d031baae6f2bd4ec2a62c554e5  union-correction2/direct_image_union.miz
f981e0ae4f092cbaf501b9e448e28eed8939e7aa177c0785a0fa196f7e4e3784  closure/saturated_subset_closure.miz
1366b34924cbc803c1d7b15cb3822e29612f3f93c41baac52219e8451ac5e59f  closure-correction1/saturated_subset_closure.miz
6f765fcab288e4a72dc082a4f001bf118df97ae57e90b4d9cb66d6bf3b91c9ab  preimage/preimage_intersection.miz
580ca03504376fb0a09adf5090849e9148a18e6e47c704050617b12b0fe043c7  order/preimage_order.miz

stdout
926f17c32379a4e6a3fbfd8f217011c4a70ac542885bb5fd8d08ccbe12229aee  saturation, saturation-correction1
7f67ff45a33700ee50b50354a22735a8419a0863b84e4f7307b7a1f565f2b318  complement, complement-correction1
8f100bd1081eae6d6f3bf1ff679567431ed84fd7f6b56e48c0ff1cdea99e5dcf  intersection, intersection-correction1
a6ddfdd1d3900ec3623c53b972b29532a564c3e5bada4202efe59e536e0daea0  union
5412e97142e0278433e953425e850053bf8c4d352eda43cb40e8c774dc1700a1  union-correction1, union-correction2
055d75b20969ac298ec7502a66c1ecd584bb10e46f063be1c09f9e7c3509d947  closure
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  closure-correction1, preimage, order (withheld result preserved)

e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  all stderr
```

The local archive `/tmp/base32-saturated.QJFGHa74/comparisons.tar.gz`
contains all inputs, raw streams, exact commands, exits, resource logs
and hash manifests, including the initial failures. Its SHA-256 is
`838e17e913339df40e0266e262c31b63695fea80fe6a35b62112a2e908429d39`.


Independent audit: the `order/preimage_order.miz` raw PASS is retained in the original archive only, not submitted as a theorem and not a new result. Exact original worker report SHA-256 `5779400d08edb7a676694c627e392212cdffebf2fada0666710e7a798521b410`. No restart or retest.
