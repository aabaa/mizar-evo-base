# Restricting position tables and comparing availability

**STOP after one complete comparison. No machine acceptance.** This
[original M2 candidate](comparison/position_visibility.miz.stopped) is
outside loadable sources. The following argument is mathematical only.

## Position restriction

Use [Base #94](injective_key_reindexing.md) at
`3ce8ee79336ebb41b0b6849efbf32d0f6ded2bf6`. Supply sets A, B and J,
a total injective map K from A to B, a table R ⊆ A × J and I ⊆ J.
Here I names the selected positions. The [M2 brief](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8212360607)
calls the selected subset J and its ambient set I.

Write S = K[R] for the image table given by #94. Define C(T) by
separating from T all pairs whose second coordinate belongs to I.
The [pair test and bound](comparison/position_visibility.miz.stopped#L6)
give C(R) ⊆ A × I and C(S) ⊆ B × I. For any target key b and position i,

    (b,i) ∈ C(S)  ⇔  i ∈ I and there exists a with K(a) = b and (a,i) ∈ R
                  ⇔  there exists a with K(a) = b and (a,i) ∈ C(R).

The [origin calculation](comparison/position_visibility.miz.stopped#L87)
retains the same a and i both ways. This is the exact image test
for K[C(R)]. Both tables lie in B × I, so every member is a pair and
the test proves **C(K[R]) = K[C(R)]** as sets.

At b = K(a), #94 gives lookup in both directions by injectivity. For
every i the [restricted lookup](comparison/position_visibility.miz.stopped#L198)
at b is equivalent to lookup at a and membership of i in I. Thus the two
sets of answers agree. Any witness works unchanged in either direction,
and one query is empty iff the other is empty. This covers empty I,
partial tables and multiple positions for the same key.

## Availability

Supply permissions V ⊆ A and W ⊆ B, and import flags M ⊆ A and N ⊆ B.
At each b = K(a) assume a ∈ V iff b ∈ W and a ∈ M iff b ∈ N.
For example, V may combine receipt and visibility requirements.
No agreement is required outside the image. Let H be the range of K.

    U  = {a ∈ V | a ∈ M or there exists i with (a,i) ∈ C(R)}
    U' = {b ∈ W | b ∈ N ∩ H or there exists i with (b,i) ∈ C(S)}

On a key edge, b ∈ H, so the [two alternatives](comparison/position_visibility.miz.stopped#L311)
agree by the flag conditions and the witness calculation. This gives
a ∈ U iff K(a) ∈ U'. Every import in U' belongs to H and every local
row already has a key in H by #94. Hence [U' ⊆ H](comparison/position_visibility.miz.stopped#L385).
Taking a preimage key for each member of U' gives **U' = K[U]**.

An import still needs permission but needs no position. Without the
intersection with H, a permitted imported key outside H would enter
U' even when both tables are empty.

For L ⊆ J × J and a supplied site s ∈ J, take the [bounded cut](comparison/position_visibility.miz.stopped#L448)

    I = {i ∈ J | (i,s) ∈ L and i ≠ s}.

It is a subset of J, so all the preceding arguments apply. For an
order L, the local witness must be strictly earlier than s. Even a loop
at s cannot qualify. For an arbitrary relation this tests the indicated
off-diagonal edge only. The import alternative is unchanged.

## Comparison record

The new module takes the public origin, lookup and support clauses of
#94 as premises. The only imports are the definitions in relations and
subset. No previous theorem was run. The initial screen covered #94,
[updates #98](https://github.com/aabaa/mizar-evo-base/pull/98) including
the excluded image characterization, the [noninjective and generator STOPs](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8212184581),
[saturation STOP](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8212455143)
and [staged transport #100](https://github.com/aabaa/mizar-evo-base/pull/100).
Their results and restrictions stand.

The screen distinguished the mathematical obligations but missed a
shared source restriction. The [fixed checker](https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-checker/src/source_sequent.rs#L3996-L4006)
rejects a theorem proof block containing no explicit `take`, including
inside its local claims. Static review after run 001 found that form in
PositionCutBound, AvailableKeySupport and StrictSitePositions and in
KeyTransportWitnesses in both M1 inputs. This suffices to stop. The raw
diagnostic itself gives no line and establishes no unique cause.
There was no repair, diagnostic run, split, relabeling or retry.

| Frozen or saved item | SHA-256 |
| --- | --- |
| Public statements and definitions | `d0d0b93d75ce441475000aba4b47dc260c2f7af4549588181e716a0754e3419c` |
| Plan | `4bbf8f4dfe7989086fece639138c84ca2f8264e2ee4d8fe743ca517db7f7d910` |
| Complete candidate | `9b20e74fa5cf6ab5f3532a60610eb5f1a4e01d3f3a53b7d94716eb02273ce02b` |
| Comparator at b909a5f | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

Both the statement and plan were frozen before the sole isolated input.
Locked offline Cargo metadata exited 0 for local base 0.1.0 with no
dependencies. Verification with the unchanged six-atom limit exited 1.
Both stderr streams were empty.

```json
{"command":"verify","error":"base: position_visibility: subset.source.unsupported_or_inconsistent","kind":"command_finished","schema_version":1,"success":false}
```

A separate read-only audit checked the saved bytes, commands, timestamps,
results and 133 earlier records. Finite enumeration for |A|, |J| ≤ 2 and
|B| ≤ 3 covered 738 cuts and 35,751 permission and import cases. Grouping
all bounded relations and sites by their predecessor sets gave 5,088
table cases and 249,306 cases with flags. These checks give no proof
credit. No table updates, abstract Structure claims, production of P,
new axiom, admission, pin, signature, Kernel, TCB or HOLD changes.
