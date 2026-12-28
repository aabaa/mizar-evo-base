# Lifting a transversal through a supplied surjection

**Comparison.** [TransversalLift](src/transversal_lift.miz#L67-L90)
passed in isolation on the first proof correction.

**Formal acceptance.** Declaration admission and independent certification
remain open. No combined package check, pin change, qualification or
coverage credit is claimed.

## Statement

This original Base result concerns successive supplied surjections
F from A onto B and G from B onto C. Each graph lies in the indicated
product, is total on its source, is single-valued and hits every target.
For every S ⊆ B and c ∈ C, construct three sets with the following
membership tests on **all** objects. Write F(x,b) for (x,b) ∈ F and
similarly for G.

    x ∈ P  ⇔  x ∈ A and ∃ b ∈ S, F(x,b)
    b ∈ Q  ⇔  b ∈ S and G(b,c)
    x ∈ R  ⇔  x ∈ A and ∃ b ∈ Q, F(x,b)
    x ∈ R  ⇔  x ∈ P and ∃ b ∈ B, F(x,b) and G(b,c)

The two tests below hold independently, including when Q is empty.

    (∃ b ∈ Q)  ⇔  (∃ x ∈ R)
    (∀ b,d ∈ Q, b = d)  ⇔  (∀ x,u ∈ R, ∃ b ∈ B, F(x,b) and F(u,b))

Together they characterize when S meets the fiber over c exactly once.
Applying the characterization at every c tests whether S is a transversal
of G. No choice of such an S is asserted.

## Mathematical distinction

The [one-map intersection law](saturated_subsets.md) concerns two
preimages along the same graph. Here restricting the middle set and
then pulling a fiber back agrees with restricting the starting points
and following two successive edges. The second test detects collisions
of **different middle values** over c. The common-source transports in
[Base #31](image_preimage.md) and [#32](equal_fiber_order.md) assume
equal fibers. Here F and G have successive domains, and injectivity of G
on S is a property to test. The [family uniqueness proof](family_uniqueness.md)
compares two supplied families. Here one c is tested at a time.

For example, let F send p and q to b, r to d, and s to e. Let G send
all three distinct values b,d,e to c. For S = {b}, R = {p,q} lies in
one F-fiber. For S = {d,e}, R = {r,s} spans two F-fibers. Both lifts
have two points and cover c, but only the first selection meets the
G-fiber exactly once. For S empty, the pairwise test is vacuous and
the existence test fails.

There is no inverse transport or comparison of subset orders (550),
saturation characterization or direct-image operation (551), partition
preorder (552), or equality of partitions and relations (554). There is
no supplied or inferred third graph to identify with a composition,
no factor map, and no construction of a family of fibers.

## Proof

The [two private cuts](src/transversal_lift.miz#L14-L26) use
[Separation](interface.json#L19) on A for each lift and on S for the
slice. The partial identity on qualifying objects is functional by
equality. Extensionality gives uniqueness. All pair coordinates are
objects, with the graph and subset notation of [relations](src/relations.miz)
and [subset](src/subset.miz).

For x ∈ A choose its F-value b ∈ B. Single-valuedness makes
[every lifted membership test](src/transversal_lift.miz#L128-L150) at x
equivalent to the corresponding test at b. It also forces any path
from x to c to pass through b. Thus x ∈ R exactly when b ∈ S and G(b,c),
giving the [two-edge description](src/transversal_lift.miz#L153-L228).
Outside A neither P nor R contains x.

For any H ⊆ B, every b ∈ H has a [representative](src/transversal_lift.miz#L231-L269)
in its lift by surjectivity of F. Conversely, each point in the lift
supplies a member of H. This proves the nonemptiness test. If H has at
most one member, the [values of two lifted points](src/transversal_lift.miz#L319-L374)
coincide. Conversely, lift any b,d ∈ H to x,u. If x and u share an
F-value, [single-valuedness at u and x](src/transversal_lift.miz#L377-L435)
forces that value to equal both d and b. Apply these tests to H = Q,
which lies in B because Q ⊆ S ⊆ B.

The local proof only uses G through its edges. The supplied surjection
conditions on G give the interpretation as a test on all its fibers.
If C is empty, totality forces B and A empty and there is no c to test.

## Isolated comparison evidence

Base parent `dea977619126614c01e99b72485379d360a547f0`. The checkout
identified in the comparator binary was clean at
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. The ELF build ID
`70ab2d00e6d30c48ab3fd6327c20e947309faa63` and SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`
match the [Base #33 record](family_uniqueness.md). The executable and
all seven inputs were hashed before and checked after each invocation.

Two invocations, one per fresh directory under
`/tmp/base-transversal.EQdsGEEM`, each with just one new theorem and the
six shared inputs below. No earlier theorem module or trace was used.
Each invocation ran offline on CPU 6 with limits of 55 CPU seconds,
59 wall seconds and 2 GiB address space. Both emitted one JSON line
and zero stderr bytes.

```sh
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 taskset -c 6 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

| Directory | Exit | stdout bytes | Wall s | Peak RSS KiB | Result |
| --- | ---: | ---: | ---: | ---: | --- |
| `initial` | 1 | 139 | 0.67 | 39200 | `kernel.theorem.unproved` |
| `correction1` | 0 | 93 | 0.72 | 39064 | `success` |

The diagnostic did not locate a step. The correction kept H fixed for
both tests, introduced witnesses for nonemptiness in both directions
and explicitly specialized the joint result to Q. The public statement
from the theorem line through the opening `proof` line was byte-identical.
The packaged source matches `correction1` byte for byte.

### SHA-256

```text
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
initial
9912d982f736fbf48636606e52d80b62fddc19db400b9340012d68e34b4121ce  foundation/src/transversal_lift.miz
984e9c438f3e5eab2b4462a07fc5d996ad982c0dd4b43fe166bdcb61779a8af9  command
4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865  exit
e862696052bb318526c1ede3a5561ed9ca5241e704f470de3ab319358e351103  usage
76cebd45a87a609dc84c7e47d67c97748cc419b39218b0b45d7155e948651184  stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  stderr
15ca54e7e3b3c8deb76cb9afd3846ed15d1c9d17789c2a899d86e3fae78b2372  statement
correction1
be2d5e22ba18fc3ac0721b763d429931f90715f8315e1006a3bd57b260cb6a96  foundation/src/transversal_lift.miz
984e9c438f3e5eab2b4462a07fc5d996ad982c0dd4b43fe166bdcb61779a8af9  command
9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa  exit
3a31a9aad5f8e3b0ae376bda9c6e10a7ecb685e3613b1898f0a62902f63903ac  usage
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  stderr
15ca54e7e3b3c8deb76cb9afd3846ed15d1c9d17789c2a899d86e3fae78b2372  statement
```

The local archive `/tmp/base-transversal.EQdsGEEM/comparisons.tar.gz`
preserves both sources, the pre-comparison statement and distinction,
shared inputs, identity records, commands, exits, raw streams, resource
logs and hash manifests. Its SHA-256 is
`286bf868860e4dc1ebdc44f242d3433c51cb1a6609d1bd5a1afff3e255fd3c24`.
