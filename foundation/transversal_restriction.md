# Restriction to supplied representatives

**Comparison.** [IsolatedEdgeInverse](src/isolated_edge_inverse.miz#L22-L36)
passed in isolation. It constructs a restriction and a partial inverse,
with both round-trip laws. The full criterion for a bijective restriction
stopped after two corrections. Only the independent result is in the package.

**Formal acceptance.** Declaration admission and independent certification
remain open. There was no combined package check, pin change, qualification
or coverage claim.

## What passed

Write G(b,c) for membership of the ordered pair in G. For **arbitrary**
sets G, S and C, including relations with several outputs at a point,
the [two witnesses](src/isolated_edge_inverse.miz#L37-L51) satisfy

    R = G ∩ (S × C)
    J ⊆ C × S
    R(b,c) ⇔ b ∈ S and c ∈ C and G(b,c)
    J(c,b) ⇔ R(b,c) and (∀ d, R(d,c) ⇒ d = b) and (∀ e, R(b,e) ⇒ e = c).

The membership law for R covers all objects. The product bound on J
excludes nonpairs. The [intersection](relations.json#L130-L139) separates
G by membership in S × C. The [reverse cut](src/isolated_edge_inverse.miz#L5-L20)
separates C × S by existence of the indicated isolated forward edge.
In each case the [Separation argument](interface.json#L19) uses the
partial identity on qualifying objects. Equality gives functionality
and extensionality gives uniqueness. The ordered pair laws identify
the two coordinates in the [reverse test](src/isolated_edge_inverse.miz#L53-L65).

The [round trips](src/isolated_edge_inverse.miz#L67-L116) give d = b
from R(d,c) and J(c,b), and e = c from J(c,b) and R(b,e). Converting
a second J-edge back to R gives [single-valuedness and injectivity of J](src/isolated_edge_inverse.miz#L118-L165).
For example, with exactly the edges (u,1), (v,1), (w,2), (w,3) and
(t,4) in R, only (4,t) is in J. The first two edges share a target.
The next two share a source. Thus the second uniqueness test has
independent content for general relations.

## Full statement that stopped

The following source is the fixed header of the unsuccessful comparison.
The archive contains the three complete sources.

```mizar
theorem TransversalRestriction:
  for B, C, G being set st
    G c= cartesian_product(B,C) &
    (for b being object st b in B holds ex c being object st c in C & ordered_pair(b,c) in G) &
    (for b, c, e being object st ordered_pair(b,c) in G & ordered_pair(b,e) in G holds c = e)
  holds for S being set st S c= B holds ex R being set st
    R c= G & R c= cartesian_product(S,C) &
    (for p being object holds (p in R iff (p in G & p in cartesian_product(S,C)))) &
    (for b, c being object holds (ordered_pair(b,c) in R iff
      (b in S & ordered_pair(b,c) in G))) &
    (for b being object st b in S holds ex c being object st c in C & ordered_pair(b,c) in R) &
    (for b, c, e being object st ordered_pair(b,c) in R & ordered_pair(b,e) in R holds c = e) &
    ((for b, d, c being object st ordered_pair(b,c) in R & ordered_pair(d,c) in R holds b = d)
      iff (for c being object st c in C holds for b, d being object st
        b in S & ordered_pair(b,c) in G & d in S & ordered_pair(d,c) in G holds b = d)) &
    ((for c being object st c in C holds ex b being object st b in S & ordered_pair(b,c) in R)
      iff (for c being object st c in C holds ex b being object st b in S & ordered_pair(b,c) in G)) &
    (((for b, d, c being object st ordered_pair(b,c) in R & ordered_pair(d,c) in R holds b = d) &
      (for c being object st c in C holds ex b being object st b in S & ordered_pair(b,c) in R))
      iff (for c being object st c in C holds
        (ex b being object st b in S & ordered_pair(b,c) in G) &
        (for b, d being object st b in S & ordered_pair(b,c) in G &
          d in S & ordered_pair(d,c) in G holds b = d)))
proof
```

### Mathematical argument for the full statement

Let G be a supplied total, single-valued graph from B into C, and
S ⊆ B. Use R = G ∩ (S × C). Each G-edge already ends in C, so on
all object pairs R(b,c) iff b ∈ S and G(b,c). For b ∈ S, totality
on B supplies c ∈ C and the very same edge belongs to R. Two outputs
of R at b coincide by single-valuedness of G.

For each c ∈ C, the inputs of R at c are precisely the members of S
with G(b,c). This yields the three equivalences.

* R is injective iff every such set of inputs has at most one member.
  Every collision in R occurs over some c ∈ C by the product bound.
* R is onto C iff every such set has a member. The witness b works
  unchanged in both directions.
* R is a bijection from S onto C iff every such set has exactly one
  member, by combining the two tests at each c.

For this G the output condition in J is automatic. Thus J has an edge
at c precisely when the fiber meets S exactly once. In the bijective
case the round trips identify J as the inverse. If S is empty, R and
J are empty. R is then injective and is onto precisely for empty C.
If G misses any c ∈ C, no supplied S passes the coverage test.
These deductions about total functions have no full comparison pass.

### Relation to earlier work

[TransversalLift](transversal_lift.md) tests one c by pulling its slice
back through a preceding surjection F. Under its hypotheses, G satisfies
the graph bound, totality and single-valuedness above. Its Q at c is
exactly the set of R-inputs at c. The new construction needs no F and
makes no selection of S. The reverse graph exists even at the level of
arbitrary relations and omits ambiguous edges.

The Base #31–34 headers and stop records were checked before choosing
the result. Neither comparison asks for [factorization](partition_constant_factorization.md),
[projection composition](partition_fiber_inclusion.md), [image algebra](image_preimage.md),
[subset transport or preimage order](equal_fiber_order.md),
[saturation](saturated_subsets.md), [refinement](partition_correspondence.md),
[partition or family uniqueness](family_uniqueness.md) or a
[row family](bounded_row_family.md). Both statements are original Base work.

## Isolated comparison evidence

Base parent `7615742fc8f8470f9cf36c581d4bafb201303a37`. The comparator's
embedded checkout was clean at `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
ELF build ID `70ab2d00e6d30c48ab3fd6327c20e947309faa63` and SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`
match the [Base #34 record](transversal_lift.md#isolated-comparison-evidence).

Five invocations in five fresh directories under `/tmp/base-transversal-restriction.ilkpy76l`.
Each had one new theorem module and the six shared inputs below.
No earlier theorem module or proof trace was used. The executable and
inputs matched their hashes before and after each run. All runs used
CPU 7 offline with limits of 55 CPU seconds, 59 wall seconds and 2 GiB
address space. Each emitted one JSON line and zero stderr bytes.

```sh
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 taskset -c 7 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

| Directory | Exit | stdout bytes | Wall s | Peak RSS KiB | Result |
| --- | ---: | ---: | ---: | ---: | --- |
| initial | 1 | 164 | 0.58 | 36296 | `subset.source.unsupported_or_inconsistent` |
| correction1 | 1 | 146 | 0.61 | 35456 | `kernel.theorem.unproved` |
| correction2 | 1 | 146 | 0.66 | 38148 | `kernel.theorem.unproved` |
| inverse | 1 | 144 | 0.50 | 35456 | `kernel.theorem.unproved` |
| inverse-correction1 | 0 | 93 | 0.53 | 35460 | `success` |

No failure located a step. The first correction named quantified
conditions with private predicates. The second specialized the edge
and equality laws and made witness transfers explicit. The repeated
diagnostic ended that branch. The independent correction proved both
endpoint implications together for one isolated edge, then instantiated
them for each round trip. The packaged source matches that pass byte
for byte. Within each branch the statement through the opening `proof`
line, including its LF, stayed byte-identical.

### SHA-256

The archive `/tmp/base-transversal-restriction.ilkpy76l/comparisons.tar.gz`
contains all inputs, scopes, identity records, commands, raw streams,
exits, resource logs and hash manifests. Its SHA-256 is
`30a74ae480d3b22c57086e2cea0badb6b610653f57c3a0ccd2f887abfa5d2a77`.

```text
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
initial
e059b1be717922b90d1abbe2f60cced02d40f59d3dbdee82a0fdf4b6e2f30e87  foundation/src/transversal_restriction.miz
cfab9015950f8cfd3b098758d721216344b09cd8be1d47eefa0934c5c4f3815a  command
aba347d75a324e3704ee6f007544ced8d1d3503b0418bf55aebaac225bd012ba  statement
4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865  exit
af31936c77df3f76fcea0dda40923c9c33c23f8572f8281ae04f313b7c77b271  stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  stderr
fc4924758ba293b8f509ca4236b8dd25c2a8622ac6626b743aa390f33bf70dc5  usage
correction1
8e61c1a6bc2f264649226ad1b9de649d6df44b7736309135b94f9734aa1b2338  foundation/src/transversal_restriction.miz
cfab9015950f8cfd3b098758d721216344b09cd8be1d47eefa0934c5c4f3815a  command
aba347d75a324e3704ee6f007544ced8d1d3503b0418bf55aebaac225bd012ba  statement
4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865  exit
8258e0afdcb6432ba0f1f6fe2c2e34e7283141725b977e60256cde00a57fb9ff  stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  stderr
3202644ebe948e27183837951c91045f74614c31f7d2846f7fa36159345ee03a  usage
correction2
7327ecf920c24686d34316ddcc791279755cb59d4875528fe00a9425f4680c62  foundation/src/transversal_restriction.miz
cfab9015950f8cfd3b098758d721216344b09cd8be1d47eefa0934c5c4f3815a  command
aba347d75a324e3704ee6f007544ced8d1d3503b0418bf55aebaac225bd012ba  statement
4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865  exit
8258e0afdcb6432ba0f1f6fe2c2e34e7283141725b977e60256cde00a57fb9ff  stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  stderr
d2d2fb592fce3b25b063f2ac2396d705fed3bcb075a21f7be52ab2e2e10930ba  usage
inverse
e7c0eed57404d615e492e08e6d9aa290786adf04ac88a222731649315f1b56d1  foundation/src/isolated_edge_inverse.miz
cfab9015950f8cfd3b098758d721216344b09cd8be1d47eefa0934c5c4f3815a  command
48f7de667fac042a9c750adc2a2aa8781f3cc76c04c6622f348067561b59fdf7  statement
4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865  exit
22c42518b55d91720a43292a09a1e455a12c4b22d67456b59a62ec326be8ca06  stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  stderr
52c3b0d15343f3b341ff19607de0cca9d833df5fb80064ebc43d8dfb5b8bc814  usage
inverse-correction1
093a4afa291644fc880e697646cb17e4542cb6c5a8e0cf7a94d50d31ca8e1a90  foundation/src/isolated_edge_inverse.miz
cfab9015950f8cfd3b098758d721216344b09cd8be1d47eefa0934c5c4f3815a  command
48f7de667fac042a9c750adc2a2aa8781f3cc76c04c6622f348067561b59fdf7  statement
9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa  exit
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  stderr
0db5e0be19a5b4f977c756b5740e556296e0ff9fb22ac2354d2afc2917af6532  usage
```
