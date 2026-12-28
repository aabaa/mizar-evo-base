# Universal and existential preimages are dual

[BoundedPreimageDuality](src/bounded_preimage_duality.miz#L38-L48) passed
isolated comparison on the first proof correction. This original Base
result carries no declaration admission, independent certification or
coverage credit.

Let R ⊆ X × Y and B ⊆ Y. Supply any D with the all-object law
y ∈ D ⇔ y ∈ Y ∧ y ∉ B, as constructed by
[MembershipEquivalenceQuotient](src/membership_quotient.miz#L18-L21)
at Y and B. The theorem proves D ⊆ Y and constructs P, Q ⊆ X with
three laws for every object x.

    x ∈ P  ⇔  x ∈ X ∧ ∀ y ((x,y) ∈ R ⇒ y ∈ B)
    x ∈ Q  ⇔  ∃ y (y ∈ D ∧ (x,y) ∈ R)
    x ∈ P  ⇔  x ∈ X ∧ x ∉ Q

Thus **P = X ∖ Q**. If x ∈ X has an empty row, then x ∈ P even for
B = ∅. If its row meets both B and D, then x ∈ Q and x ∉ P.
Outside X neither cut contains x.

## Proof

The [two private cuts](src/bounded_preimage_duality.miz#L5-L30)
use the exact definitions from [the universal construction](src/bounded_universal_preimage.miz#L5-L17)
and [the existential construction](src/bounded_relation_preimage.miz#L5-L16).
Both use [Separation](interface.json#L19) on X with the partial identity
on qualifying objects, functional by equality. Extensionality determines
each cut.

The [product bound](src/bounded_preimage_duality.miz#L86-L119) puts
the first coordinate of every hit in X, so the test for Q needs no
source guard. [Any hit in D](src/bounded_preimage_duality.miz#L125-L159)
exhibits an edge ending outside B. Conversely, the second coordinate
of every edge lies in Y, so [an edge ending outside B would witness a hit in D](src/bounded_preimage_duality.miz#L161-L195).
No row needs a chosen value.

[Monotonicity, emptiness and union](bounded_preimage_operations.md)
concern existential tests alone. The [surjection law](image_preimage.md#relative-complements)
compares two existential preimages using totality and single-valuedness.
Here the universal test is essential for empty and mixed rows. The proof
constructs no coordinate restriction of R and leaves earlier stops intact.

## Isolated comparison

Base parent `6b21a63a1fb1da007bd7138e98c92cd31e395d98`. Before and
after each invocation the comparator checkout was clean at
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. ELF build ID
`70ab2d00e6d30c48ab3fd6327c20e947309faa63` and SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`
matched the [prior record](bounded_universal_preimage.md#isolated-comparison).
Each fresh package contained the six shared inputs and this module only.
All input hashes were stable. No previous theorem or trace was run.

The initial refusal named no proof step. The correction introduced
[a private predicate](src/bounded_preimage_duality.miz#L32-L36) for
the supplied difference law and unfolded it in a local proof. The
public statement through its final LF stayed byte-identical.

| Directory | Exit | Stdout bytes | User + system s | Wall s | Peak RSS KiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| initial | 1 | 165 | 0.25 + 0.20 | 0.45 | 35460 |
| correction1 | 0 | 93 | 0.28 + 0.22 | 0.51 | 35460 |

Commands in the respective directories under `/tmp/base-es-duality.GxG5M13K`

```sh
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/tmp/base-es-duality.GxG5M13K/initial/target RAYON_NUM_THREADS=1 OMP_NUM_THREADS=1 taskset -c 6 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR=/tmp/base-es-duality.GxG5M13K/correction1/target RAYON_NUM_THREADS=1 OMP_NUM_THREADS=1 taskset -c 6 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

Stdout in run order, with both stderr streams empty

```jsonl
{"command":"check","error":"base: bounded_preimage_duality: subset.source.unsupported_or_inconsistent","kind":"command_finished","schema_version":1,"success":false}
{"command":"check","error":null,"kind":"command_finished","schema_version":1,"success":true}
```

### SHA-256

The local archive `/tmp/base-es-duality.GxG5M13K/comparisons.tar.gz`
preserves both complete inputs, statements, commands, raw streams, exits,
resource logs, identity checks and the full manifest.

```text
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
9c59321ada213701adbe9c1f41fc3839edb805846d3964111e448776f671007b  statement
a292b96007162ee78fee28d6a1890c7a8a916d0e4009c28830d0ff37317bd07c  correction1/command
9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa  correction1/exit
8fa4a48baef63e170589915ae04b012f6209d8ca69fd94e0da42a6eef7337204  correction1/foundation/src/bounded_preimage_duality.miz
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  correction1/stderr
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  correction1/stdout
7ea27570ca26d59ea6b0b6ff0519433de7e4408581e748b6884e1bf5602390ab  correction1/usage
51324fc5bdfaa52878abf5ff75d36bd9048d29ffb8c57bb84775982aa8e8ec0c  initial/command
4355a46b19d348dc2f57c046f8ef63d4538ebb936000f3c9ee954a27460dd865  initial/exit
1e83435b5feb04df072c1103f68c8d91b2e559a0c64b229dd40cffcc0664f952  initial/foundation/src/bounded_preimage_duality.miz
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  initial/stderr
1f75e769715a75e72d7fdb1796f5ae1eeddc348d8e92136be75839d3e88d0539  initial/stdout
b2f4a7202ccfd71f8020df960d4af542d35bc9993ce7619ce7eb8346b6b65834  initial/usage
61965d4b05f1fff2c4a6c08037c13bbe32f3c728d957d080179d5fc538d3520e  manifest.sha256
0d25c10095918dfb250b183eb3b9700ca85d4d0cd63879eaf0b5260de56081ad  comparisons.tar.gz
```
