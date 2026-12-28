# Finite enumeration and its unique length

**Decision for Base `ff3036f6df2749f3b041da2c82074cb20a721896`.**
Keep the existing owners. [Base 2026](Cargo.toml) has [ordered pairs
and range](src/relations.miz), but lacks the natural ordinal, exact graph
domain and finite sequence declarations needed here. No approved transfer
was found. [Foundation](README.md#scope-and-dependencies) cannot import Formal.

## What Base already owns

The 2025 package `evo_foundation` has a separate source history. Processor
[X-DATA][pin] transports Base [X-REL][rel] and [X-NUM][num] together.
Its [finite_set(S)][set] requires a single-valued graph on a finite
ordinal n with range exactly S. Repetition is [explicitly allowed][packet].
Both `[a]` and `[a,a]` list the same singleton. Their lengths differ.
Taking the length of that existential witness would therefore be unsound.

The [package identity check][owners] distinguishes 2025 `miz_core.in`
from 2026 `core.in` even under aliases. The [comparison collector][edition]
requires 2026. Neither renaming the package nor changing its edition
preserves the pinned inputs. The [2026 handoff][map] is still required.

## Where the proofs live

Formal [FolFiniteDef][fol] allows repeats. [LibEnumeratesDef][lib] adds
uniqueness of the index for each value. Both require set members and
use an exact graph on a zero-based natural ordinal. The [two open
declarations][plan] have matching proofs in a different module.

| Required result | Existing Formal source |
| --- | --- |
| A finite A has an enumeration E of some length n | [EcEnumerationExists][exists] in #174, up to bound names. [Packing][pack] skips repeats and appends each new value at the output cursor. [EcEnumerateNatural][natural] establishes coverage through the input length. |
| Two enumerations of A have equal lengths | [EcEnumerationLengthUnique][unique] in #174 has exactly the supplied hypotheses. EcEnumCard derives the [prefix condition][grid] from each graph. [Cancellation][cancel] removes a common value from each nonempty listing by moving its last value into the vacated position. [EcNaturalRigid][rigid] uses least failure on the ordinal. |
| Existence and uniqueness of the natural result | [EcTrcSizeContract][size] in #175 proves the [guarded size specification][tracer]. For finite A it supplies a natural n and a [witness][witness] at n, and for every set m such a witness exists iff m = n. Only the length is unique. |

The [historical comparison recipe][recipe] names Processor `09c54809`
and selects Tracer union, update and successor. It excludes `TrcSizeDef`.
The proof derives the result without assuming a size function. Formal's
[language pin][language] remains `22d63fd0`. These source proofs supply
no Base import or official verification receipt.

## Minimum handoff

1. Reconcile X-NUM and X-REL in one authorized 2026 Base source packet.
   Prove agreement of zero, successor and [natural guards][nat] with
   [Formal ordinals][fol], including set witnesses, irreflexivity and
   least elements via regularity and linearity. Prove the [pair equality][pair]
   on set coordinates and pair injectivity. Preserve all-object row checks.
2. Reuse X-DATA. For each object row obtain set witnesses for its key
   and value. Exact domain gives totality on n, and exact range gives
   coverage in both directions. Conversely, recover domain and range
   from the Formal rows by pair injectivity, excluding junk rows and
   retaining single-valuedness. The empty graph gives length zero.
   To count, remove repeats and prove equal values at indices in n imply
   equal indices. Cancellation applies to these duplicate-free graphs.
3. Keep the correspondence in the Formal client, as in the [prefix client][client].
   Any move of the common proofs into Base first needs Base-owned graph
   update, successor and finite induction with their proofs. Preserve one
   owner per declaration. No order choice or total size on arbitrary sets.

No new proof input. The supplied-length law is already present. Base #19–47,
the standalone `PlanFiniteInjectionBound` STOP, the [finite and cardinal
screen][screen] and ZFMISC_1 T135/T137/T138 remain untouched.

[pin]: https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/tests/fixtures/x-data/pin.json
[rel]: https://github.com/aabaa/mizar-evo-base/blob/92133a5f69dbb8c5c1ccfcdd359ab6754eb3d04c/foundation/src/relations.miz#L46-L76
[num]: https://github.com/aabaa/mizar-evo-base/blob/d5b7216fceffc8c48957013c207cd7655de3b202/foundation/src/numeric.miz#L4-L43
[set]: https://github.com/aabaa/mizar-evo-base/blob/34f59e1bc38fc75ecb254069abfc86c12578d6de/foundation/src/finite.miz#L11-L42
[packet]: https://github.com/aabaa/mizar-evo-base/blob/34f59e1bc38fc75ecb254069abfc86c12578d6de/foundation/finite-interface.json#L46
[owners]: https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-test/tests/foundation_pin.rs#L3204-L3229
[edition]: https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/crates/mizar-checker/src/source_sequent.rs#L1598-L1607
[map]: https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/doc/design/mizar-core/en/tracer_computability.md#L89-L91
[fol]: https://github.com/aabaa/mizar-evo-formal/blob/16c7052842720861ab9cdfeac1e8bb76d12b6ae8/formal/fol/syntax.miz#L172-L244
[lib]: https://github.com/aabaa/mizar-evo-formal/blob/16c7052842720861ab9cdfeac1e8bb76d12b6ae8/formal/foundation/collections.miz#L68-L76
[plan]: https://github.com/aabaa/mizar-evo-formal/blob/16c7052842720861ab9cdfeac1e8bb76d12b6ae8/formal/foundation/collection_lemmas.miz#L398-L410
[exists]: https://github.com/aabaa/mizar-evo-formal/blob/16c7052842720861ab9cdfeac1e8bb76d12b6ae8/checker/rup_transition.miz#L10456-L10502
[pack]: https://github.com/aabaa/mizar-evo-formal/blob/16c7052842720861ab9cdfeac1e8bb76d12b6ae8/checker/rup_transition.miz#L7686-L7940
[natural]: https://github.com/aabaa/mizar-evo-formal/blob/16c7052842720861ab9cdfeac1e8bb76d12b6ae8/checker/rup_transition.miz#L8969-L9008
[unique]: https://github.com/aabaa/mizar-evo-formal/blob/16c7052842720861ab9cdfeac1e8bb76d12b6ae8/checker/rup_transition.miz#L10405-L10445
[grid]: https://github.com/aabaa/mizar-evo-formal/blob/16c7052842720861ab9cdfeac1e8bb76d12b6ae8/checker/rup_transition.miz#L9013-L9104
[cancel]: https://github.com/aabaa/mizar-evo-formal/blob/16c7052842720861ab9cdfeac1e8bb76d12b6ae8/checker/rup_transition.miz#L9846-L10101
[rigid]: https://github.com/aabaa/mizar-evo-formal/blob/16c7052842720861ab9cdfeac1e8bb76d12b6ae8/checker/rup_transition.miz#L10102-L10401
[size]: https://github.com/aabaa/mizar-evo-formal/blob/8ae8d95d0d2fd87d05fe45d03cfc6fa0c86fdd52/checker/rup_transition.miz#L10504-L10627
[tracer]: https://github.com/aabaa/mizar-evo-formal/blob/8ae8d95d0d2fd87d05fe45d03cfc6fa0c86fdd52/tracer/values.miz#L65-L72
[witness]: https://github.com/aabaa/mizar-evo-formal/blob/8ae8d95d0d2fd87d05fe45d03cfc6fa0c86fdd52/checker/rup_transition.miz#L6957-L6961
[recipe]: https://github.com/aabaa/mizar-evo-formal/blob/8ae8d95d0d2fd87d05fe45d03cfc6fa0c86fdd52/tests/checker/rup-link.sh#L1-L62
[language]: https://github.com/aabaa/mizar-evo-formal/blob/8ae8d95d0d2fd87d05fe45d03cfc6fa0c86fdd52/docs/upstream-spec.md#L5-L13
[nat]: https://github.com/aabaa/mizar-evo-base/blob/d5b7216fceffc8c48957013c207cd7655de3b202/foundation/src/numeric.miz#L9-L24
[pair]: https://github.com/aabaa/mizar-evo-base/blob/34f59e1bc38fc75ecb254069abfc86c12578d6de/foundation/src/finite.miz#L5-L9
[client]: https://github.com/aabaa/mizar-evo-formal/blob/16c7052842720861ab9cdfeac1e8bb76d12b6ae8/formal/foundation/base_prefix.miz#L1-L12
[screen]: https://github.com/aabaa/mizar-evo-mml/blob/14f14042149569de815c9b281cd403f3c4f02788/reports/relat_2_t3_t31.md#L18-L20
