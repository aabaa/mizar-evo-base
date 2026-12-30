# Reindexing a relation along an injection

[InjectiveKeyReindexing](src/idempotent_self_map_splitting.miz#L802)
is an original Base result for comparison on Draft #90 at
`57450459fc8ba44c3e7c044b5e119d836e2c13de`. The extension uses the
existing private predicates `functional_graph` and `via`. The first 747
lines and both imported modules are unchanged.

## Construction

Supply sets A, B, I, a total injective graph K from A to B, and any
R ⊆ A × I. The theorem gives two sets by bounded separation.

| Witness | Bound | Membership test |
| --- | --- | --- |
| [Renamed rows S](src/idempotent_self_map_splitting.miz#L772) | B × I | (b,i) ∈ S iff some a satisfies (a,b) ∈ K and (a,i) ∈ R |
| [Pullback T](src/idempotent_self_map_splitting.miz#L779) | A × I | (a,i) ∈ T iff some b satisfies (a,b) ∈ K and (b,i) ∈ S |

The [forward proof](src/idempotent_self_map_splitting.miz#L861)
checks that each candidate row fits the target rectangle. Every row
therefore comes from a key in the image. For (a,b) ∈ K, injectivity
identifies any source of (b,i) with a. This gives
[lookup in both directions](src/idempotent_self_map_splitting.miz#L951)
at the same i, including absence.

The [reverse proof](src/idempotent_self_map_splitting.miz#L1012)
uses totality to find a key for each row of R. Following K and then S
reads only the restriction of S to the image of K. Both T and R lie in
A × I, so pairwise agreement gives [agreement on every object](src/idempotent_self_map_splitting.miz#L1101)
and T = R. The witnesses are taken explicitly at
[the pullback](src/idempotent_self_map_splitting.miz#L1077) and
[the forward cut](src/idempotent_self_map_splitting.miz#L1255).

[Preservation](src/idempotent_self_map_splitting.miz#L1152) compares two
values at a common source key. [Reflection](src/idempotent_self_map_splitting.miz#L1198)
compares them at its image. Thus R is single-valued iff S is.
An empty R gives empty S and T. If a key has no row, its image has none.
There is no nonemptiness or coverage assumption on R, and K need not
be onto B.

## Saved comparison

The original saved binary matched the supplied SHA-256 and the saved
CLI reference. Its x86-64 libraries resolved. The processor revision
`b909a5faba5cb31877c17e0d6f6359db3972eb55` comes from the saved
provenance record.

| Input | SHA-256 |
| --- | --- |
| Comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Parent module | `d653198c2e3de4eb1b7769adc2f896032b117b06bb514d559e3f8dbbcd28ab48` |
| Checked module | `77ddfe5b320c50dec637097710edb8af3f026ab06157589b911c2008c36428b0` |

One isolated package contained the workspace manifest and lock, the
Foundation manifest and lib.rs, relations.miz, subset.miz and the full
extended module. Both commands exited 0 on the first run.

```sh
cargo metadata --locked --offline --format-version 1
cargo-mizar-fixed mizar verify --locked --offline --message-format json
```

Metadata listed local base 0.1.0 with no dependencies. Verification
returned success with no diagnostics. The six-atom rule stayed in force.
No build, external solver, new axiom, choice principle or standalone
recheck of earlier work was used.

A separate read-only script checked the saved statement, witnesses,
input hashes, commands and output. Finite checks covered every injection
and relation on initial segments with |A|, |I| ≤ 3 and |B| ≤ 4. Of 19,420
cases, 260 had empty R, 6,740 had nonempty R with incomplete domain,
and 15,700 had multiple values at some key. These counts can overlap.
Negative controls covered a collision, a missing key, extraneous rows,
a nonpair and a changed value.

This local Draft records comparison evidence only. Existing STOP
decisions, the Formal pin, admission status, Kernel and TCB are unchanged.
