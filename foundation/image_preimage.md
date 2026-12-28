# Preimages of complements and subsets corresponding across equal fibers

**Comparison.** Two original Base theorems passed separately. Both use
supplied graphs contained in the indicated products, total on the source,
single-valued and onto the target. All coordinates are objects. The
notation F(x) below abbreviates the unique output in a row of F.

**Formal status.** Declaration admission and independent certification
remain open. No combined package check, pin change or coverage claim is
included. The separate image and intersection comparison stopped.

## Relative complements

[PreimageRelativeComplement](src/preimage_complement.miz#L30-L45) takes
R from A onto B and any T ⊆ B. It constructs three sets by their exact
membership laws on all objects.

    D = B ∖ T      P = R⁻¹[T]      Q = R⁻¹[D] = A ∖ P

For x ∈ A, totality gives y ∈ B with (x,y) ∈ R. By single-valuedness,
[the test for any H](src/preimage_complement.miz#L74-L116) at this x
is equivalent to y ∈ H. Applying it to T and D gives opposite answers.
Both preimages exclude every x outside A. Surjectivity is retained in
the supplied graph conditions and is unnecessary for this identity.

## Equal fibers

[EqualFiberSubsetCorrespondence](src/equal_fiber_subsets.miz#L52-L83)
takes F from A onto B and G from A onto C with the same fibers, meaning
F(x) = F(u) iff G(x) = G(u) for x,u ∈ A. The output labels can differ.
For each T ⊆ B it constructs

    U = G[F⁻¹[T]] = {c ∈ C | ∃ x ∈ A, G(x) = c and F(x) ∈ T}.

It proves G⁻¹[U] = F⁻¹[T] pointwise on A and proves U unique among
**all** subsets of C with that preimage. If G(x) ∈ U, its witness u
has G(u) = G(x), hence [F(u) = F(x)](src/equal_fiber_subsets.miz#L117-L182).
Conversely [x itself witnesses selection](src/equal_fiber_subsets.miz#L184-L218)
when F(x) ∈ T. For [uniqueness](src/equal_fiber_subsets.miz#L235-L292),
each c ∈ C has a row of G ending in c. This row tests membership in any
candidate subset exactly. The subset bounds exclude stray members.
Swapping the graphs gives the inverse correspondence by uniqueness.
That last observation is a consequence, with no separate comparison.

The [complement and preimage cuts](src/preimage_complement.miz#L17-L28)
and the [transport cut](src/equal_fiber_subsets.miz#L44-L50) use the
[existing Separation derivation](interface.json#L19) on B, A and C,
respectively. The partial identity on each qualifying object is functional
by equality. Extensionality gives uniqueness. Empty sources force empty
targets by surjectivity and all the cuts are then empty.

The [Base constructors](src/relations.miz) include range of a relation.
The earlier `RangeIntersectionWithPreimageAgreement` at `b93c07f` relates
two ranges with coincident input witnesses. The rectangular restriction
and range transfer results at `b9b40e8` describe retained edges and their
values. Neither gives these subset laws. The [partition projection](partition_projection.md)
identifies individual fibers and [cancellation](partition_constant_factorization.md)
compares proposed graphs over the blocks. These proofs import only
`relations` and `subset`, and use no factorization existence result.

## Isolated comparisons

Base parent `76de6d0ccaae357f06f41bfbf690361f5b7c553b`. The comparator's
embedded checkout was clean at `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
The ELF build ID `70ab2d00e6d30c48ab3fd6327c20e947309faa63` and SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`
matched the [previous record](partition_projection.md#comparison-evidence)
before and after the comparisons.

Six invocations, one per fresh directory, each with one new theorem and
the six unchanged inputs listed below. Each emitted one JSON record and
zero bytes on stderr. All input hashes matched before and after. Limits
were CPU 7 only, 55 CPU seconds, 59 wall seconds and 2 GiB address space.

```sh
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 taskset -c 7 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

| Directory | Exit | stdout bytes | Wall s | Peak RSS KiB | Result |
| --- | ---: | ---: | ---: | ---: | --- |
| `image` | 1 | 161 | 0.42 | 35464 | `subset.source.unsupported_or_inconsistent` |
| `image-correction1` | 1 | 143 | 0.45 | 35460 | `kernel.theorem.unproved` |
| `image-correction2` | 1 | 143 | 0.46 | 35456 | `kernel.theorem.unproved` |
| `correspondence` | 1 | 142 | 0.55 | 35460 | `kernel.theorem.unproved` |
| `correspondence-correction1` | 0 | 93 | 0.58 | 35460 | success |
| `complement` | 0 | 93 | 0.49 | 35460 | success |

The stopped `SurjectiveGraphImagePreimage` goal for F from A onto B and
T ⊆ B required P ⊆ A with the exact preimage law, F[P] = T and
F[S ∩ P] = F[S] ∩ T for every S ⊆ A. Images used the range of F
intersected with the corresponding rectangle. The first correction named
the graph guard and separated the range tests. The second made row
witnesses explicit. The repeated error ended this branch. All three
sources stay outside the package. The correspondence correction grouped
the two F rows in a private predicate and proved that premise separately.
The diagnostics did not identify failing steps.

SHA-256 of the public statement from the theorem line through the opening
`proof` line stayed identical across attempts for each goal.

```text
1c103d893c90345f8fe7b0219612d1813af372691ef4f314c0bdefd2c548899d  SurjectiveGraphImagePreimage
bb4f94194b0e0ad4149f07fe6f0ea8aa93f50c4c26eee22fe23b532ecf26ef1b  EqualFiberSubsetCorrespondence
834a5098ae7991c89cd1ae8402c304f504d1b53ca0f1846ef3af10ecabdcd048  PreimageRelativeComplement
```

Input and output SHA-256 values follow. Candidate paths are relative to
each directory's `foundation/src`.

```text
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
d587ff8cd903644496d06a6006fa93fa94eaacde0c20ab2765cc2078d80ea75c  image / graph_image_preimage.miz
3e17410ccca55dc14480a7ce5f02d2c7b14a28309e02d46c09870ada801594c0  image-correction1 / graph_image_preimage.miz
bc4b60b07a08cdab4686d06800d83975f9118fe81849c0198072d2fbfb9ff8f5  image-correction2 / graph_image_preimage.miz
9a24f2cb6998297fce1abb55eea15be8c2e395da07fcfae303fd3ba768684eea  correspondence / equal_fiber_subsets.miz
0bce6aa7123a163fa10760d6711730d1b3340af56a3f6aeea84f02556ab15f97  correspondence-correction1 / equal_fiber_subsets.miz
afba2f969590c96ed4c5ef854a0ff140a20249af11af2b2e605d426599a917c8  complement / preimage_complement.miz
d96605dffd58817f020a0fe535d49480bd1dfaf0c84bcbe1ae72bf5d92915800  image/stdout
908ec2e101a7b5bd9a94e96a2050488a4d1f7b449e331f43ac29b226945d0d36  both image corrections / stdout
bab7b87d6f53fb52978711751e0dfc36366131953e22f6e44df4466d9f7b3317  correspondence/stdout
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  both successes / stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  all stderr
```

The local `comparisons.tar.gz` archive preserves every input, command,
exit, raw stream, resource log and per-run hash manifest. Its SHA-256 is
`fe1253d6911678b93bc082a6f031f85a7f33212819030c9f99e1a8029606267a`.
