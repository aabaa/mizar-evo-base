# Updating a position table before or after a key change

[IndexedPositionTable](src/idempotent_self_map_splitting.miz#L1321)
takes a total map F from occurrence indices W to representatives A,
a relation H ⊆ W × I of supplied positions, and a total injection
K from A to B. It constructs R inside A × I by bounded separation.

> (a,i) ∈ R iff some w has F(w) = a and (w,i) ∈ H.

Thus the positions at a are the union of the positions supplied by all
its occurrences. F may repeat a representative. H may be empty, partial,
or multivalued. For one position per occurrence, supply its graph as H.
Only K must be injective.

The proof applies [InjectiveKeyReindexing](injective_key_reindexing.md)
to R. Write K[R] for the resulting table S ⊆ B × I. At every K(a),
S has exactly the positions of a in R. S has no rows at other keys.
These two conditions define [table_transport](src/idempotent_self_map_splitting.miz#L1288).
The [uniqueness proof](src/idempotent_self_map_splitting.miz#L1966)
compares two supported tables at each image key, then uses the product
bound to conclude equality on all objects. This also covers empty tables
and injections that miss keys of B.

## Commutation

Let T ⊆ A × I, a ∈ A, b = K(a), and p ∈ I.
[PositionTableCommutation](src/idempotent_self_map_splitting.miz#L1720)
establishes transport for each pair of results. Together with the
[product bounds](src/idempotent_self_map_splitting.miz#L1461) and
uniqueness this gives the following equalities.

| Operation | Result in B × I |
| --- | --- |
| Union | K[R ∪ T] = K[R] ∪ K[T] |
| Delete every position of a | K[erase_rows(a,R)] = erase_rows(b,K[R]) |
| Replace all positions of a by p | K[put_row(a,p,R)] = put_row(b,p,K[R]) |

The decisive step is K(x) = K(a) iff x = a. Thus both sides erase
exactly the intended rows. Overwrite inserts (a,p) even if a was absent.
[OtherKeyLookup](src/idempotent_self_map_splitting.miz#L1712) preserves
both presence and absence at every other key through either edit.

[RepeatedRepresentative](src/idempotent_self_map_splitting.miz#L1430)
distinguishes deleting an occurrence from deleting a representative.
If w and v both represent a and v supplies i, removing w from H still
leaves v as a witness for (a,i) when v ≠ w. Even if the two contributions
are identical, removing a from R leaves no (a,i).

[PositionTableFunctionality](src/idempotent_self_map_splitting.miz#L1554)
preserves single-valuedness through deletion and overwrite on either
rectangle. Two single-valued tables may be joined when they agree on
shared keys. Without agreement, {(a,i)} ∪ {(a,j)} with i ≠ j is already
a counterexample. K preserves and reflects single-valuedness.

## Draft comparison

The first 1,259 lines are unchanged from [Base #94](https://github.com/aabaa/mizar-evo-base/pull/94).
The comparison used the saved executable and the original six-atom limit.

| Item | Identifier |
| --- | --- |
| Parent commit | `3ce8ee79336ebb41b0b6849efbf32d0f6ded2bf6` |
| Parent tree | `e0ce39d3fbfcc85a6bfb168cae347c75bc86a6d0` |
| Processor from saved provenance | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Verified module SHA-256 | `2e3d497ba87d1ce83e8b8148eff76f39b40e01e78856b282a84393e9c52818c2` |

Diagnostic inputs 001–023 omitted both parent theorems. The only full
input, 024, contained the extended source, relations.miz, subset.miz,
lib.rs, both manifests and Cargo.lock. Both commands exited 0.

```sh
cargo metadata --locked --offline --format-version 1
cargo-mizar-fixed mizar verify --locked --offline --message-format json
```

The separate read-only audit checked the saved inputs, commands,
statements and outputs. Independent enumeration used |W| ≤ 3, |A| and
|I| ≤ 2, |B| ≤ 3. It covered 792 indexed supplies (720 with repeated
representatives), 222 unique targets, 2,322 unions, 378 deletions and
636 overwrites. In 786 occurrence deletions another occurrence supplied
the same position. These counts describe different checks and may overlap.

This draft concerns relations on supplied sets only. It makes no claim
about abstract Structure equality or generation of P. Existing STOP
decisions, admission, the Formal pin, signatures, HOLD, Kernel and TCB
remain unchanged. No new axiom, choice principle, build or external
solver was used.
