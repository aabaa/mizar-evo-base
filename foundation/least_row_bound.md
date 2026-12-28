# The least bound for equivalence rows

**Comparison.** [LeastRowBound](src/least_row_bound.miz#L74-L102) passed
in isolation on the first correction. The statement was unchanged.

**Formal acceptance.** Declaration admission and independent certification
remain open. This original Base result changes no pin, qualification or
MML credit.

## Exact criterion

Supply sets A, E, B and Q. As in [#34](src/bounded_row_family.miz#L45-L56),
E ⊆ A × A is reflexive on A, symmetric and transitive. For a set C,
Row(x,C) means y ∈ C ⇔ (x,y) ∈ E for every object y. The only further
hypothesis is the exact cut, for every object z,

    z ∈ Q  ⇔  z ∈ B ∧ ∃ C set (z = C ∧ ∃ x ∈ A Row(x,C)).

Write Hit(x,Q) for ∃ C ∈ Q with x ∈ C and Supply(x,V) for ∃ D ∈ V
with Row(x,D), using set witnesses C and D. The theorem proves

    ∀ x ∈ A, Hit(x,Q) ⇔ Supply(x,B)
    (∀ x ∈ A Hit(x,Q)) ⇔ (∀ x ∈ A Supply(x,B))
    ∀ V, Q ⊆ V ⇔ (∀ x ∈ A with Hit(x,Q), Supply(x,V)).

The [third law](src/least_row_bound.miz#L197-L315) applies even if B
misses whole classes. When Q covers A, the [last conclusion](src/least_row_bound.miz#L426-L491)
gives Supply(x,Q) for every x ∈ A and, for **every** set V,

    Q ⊆ V  ⇔  ∀ x ∈ A Supply(x,V).

Thus Q itself qualifies and is the unique least bound by inclusion.
For another supplied bound B′ whose exact cut Q′ covers A, the first
law applied to that cut gives supply in B′, hence Q ⊆ B′. Every member
of Q is represented, so it also survives in Q′. Interchanging the two
cuts gives Q = Q′. This last application is a consequence of the theorem.

Mere coverage by arbitrary members of B′ would be insufficient. For
the identity relation on A = {a,b} with a ≠ b, B′ = {A} covers A by
ordinary membership but supplies neither singleton row. When A is empty,
Q is empty and every bound qualifies. When A is inhabited and B is empty,
the third law still holds and full coverage fails.

## Proof and scope

1. Suppose Q ⊆ V and x lies in C ∈ Q. The cut gives a representative
   u ∈ A for C. Since E(u,x), symmetry and transitivity give
   E(x,y) ⇔ E(u,y) for every y. Thus the [same C](src/least_row_bound.miz#L154-L195)
   supplies x in V.
2. Conversely take C ∈ Q and its own representative x. Reflexivity
   gives x ∈ C. If V supplies rows at the covered points, it gives D ∈ V
   with Row(x,D). C and D agree on every object, so C = D. This proves
   inclusion without a second family of representatives.
3. [Apply the criterion to V = B](src/least_row_bound.miz#L317-L390)
   using Q ⊆ B. Conversely a row at x in B survives the cut with witnesses
   C and x, and contains x by reflexivity. Quantifying gives the global
   equivalence. Under coverage the restriction to covered points vanishes.
   Taking V = Q gives supply in Q itself.

[#34](bounded_row_family.md) constructs the cut. [#35](covered_row_partition.md)
derives a partition under sufficient supply. Here Q is supplied and the
question is which other bounds must contain it. Unlike
[RowFamilyUniqueness](src/row_family_uniqueness.miz#L30-L47), V may contain
unrelated objects and Q may be incomplete. There is only one relation,
with no comparison of common-block graphs as in the
[stopped statement](family_uniqueness.md#two-partitions-and-their-common-block-relations).

The proof adapts the [change of representative](src/covered_row_partition.miz#L305-L346)
under the cut alone and [row extensionality](src/row_family_uniqueness.miz#L72-L105)
after deriving supply at the particular point. Only `.relations` and
`.subset` are imported. No prior theorem or proof trace, choice,
powerset construction or universe argument is used.

## Isolated comparison record

Base parent `27a52bf267a1e39c27699f2ee0de8b469fb886e3`, tree
`56f3b618432635ee546fcbe74897cd9aab353f93`. The comparator's embedded
checkout was clean at `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
ELF build ID `70ab2d00e6d30c48ab3fd6327c20e947309faa63` and SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`
matched the [#35 record](covered_row_partition.md#isolated-comparison-record).
Binary and seven input hashes matched before and after each invocation.

Two invocations, one in each fresh directory under
`/tmp/base35-least.GZeC66Ew`. Each checked one new theorem with six
unchanged support files. No prior test or combined package check was run.

```sh
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 taskset -c 7 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

| Directory | Private predicates | Exit | Stdout bytes | CPU seconds (user + system) | Wall seconds | Peak RSS KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| initial | 9 | 1 | 138 | 0.38 + 0.19 | 0.57 | 35596 |
| correction1 | 10 | 0 | 93 | 0.45 + 0.24 | 0.69 | 37588 |

Each stderr was empty. Stdout in run order

```jsonl
{"command":"check","error":"base: least_row_bound: kernel.theorem.unproved","kind":"command_finished","schema_version":1,"success":false}
{"command":"check","error":null,"kind":"command_finished","schema_version":1,"success":true}
```

The diagnostic gave no step location. The correction specialized the cut
and the guarded supply test explicitly, split both directions of the
global equivalence and named the least-bound conclusion locally.
The theorem line through the LF before `proof` matched byte for byte
(1,638 bytes). Only the passing source is in the package.

SHA-256 for shared inputs, both sources, the common statement and command,
and each result

```text
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
899065fc76665392a5e5f21a1893cd64d57f730396d2574035299fe0a40a97bd  initial/foundation/src/least_row_bound.miz
90384812aae60012185b225349cba615903095e4146d8f20516a9208e886963c  correction1/foundation/src/least_row_bound.miz
cfab9015950f8cfd3b098758d721216344b09cd8be1d47eefa0934c5c4f3815a  command
1a6cf2e60865d27693f0a88ab540de2532d9aa98ee9b55fd578daff622aabbda  statement
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  stderr
4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865  initial/exit
87f19a404bf9562d20d92af6cc2ed3bb849e2c79ea2252f7da1ffa2454153cd9  initial/usage
5eba2ca3644d9bee4fe43b8f5a153e3ac6ea52dd9cf46198d633469e26040673  initial/stdout
9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa  correction1/exit
271faba61e7f66fa9e98d4b713bdc99966bbaa02df4b2bf6b8643a3f2a140e55  correction1/usage
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  correction1/stdout
```

The local archive `/tmp/base35-least.GZeC66Ew/comparisons.tar.gz`
(SHA-256 `7f771ffb4e4ae56480b898e12aa0e9fe2c104adb0eeccffb3d0a55a3b6cfffe7`)
preserves both original inputs, statements, commands, exits, streams,
resource logs, identity checks and manifests.
