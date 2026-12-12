# Mizar Evolution Base

The small shared mathematical and executable library for Mizar Evolution.

## Scope

Base is independently distributed from the large mathematical library, so ordinary mathematical formalization and software verification need not fetch the entire MML repository.

The planned Cargo workspace has two separate package roles:

- **[Foundation](foundation/README.md):** the shared TG-based mathematical foundation, elementary sets, relations, functions, basic types and definitions, and the laws required by the initial executable library. It has no dependency on Stdlib or MML.
- **[Stdlib](stdlib/README.md):** the initial executable algorithms and Native Bindings over the same Foundation declarations, with admitted mathematical contracts, representation mappings and correspondence. Reuse Rust libraries under the specified trust and value-semantics rules.

Advanced algebra, topology, analysis and other general mathematical theories belong in MML. Do not duplicate mathematical domains solely for execution. Keep the dependency footprint small; add shared material only when needed by the approved common interfaces and executable scope. Package names, exact module layout and dependency pins are implementation-design work.

See the [Foundation design proposal](foundation/design.md) for TG membership, static typing, Boolean values, unchecked source examples and staged handoffs to the processor and Stdlib.

## Related repositories

- [mizar-evo](https://github.com/aabaa/mizar-evo): processor, proof verification and Rust code generation.
- [mizar-evo-mml](https://github.com/aabaa/mizar-evo-mml): mathematical library and ordered first-100 MML coverage inventory.
- [mizar-evo-formal](https://github.com/aabaa/mizar-evo-formal): independent formalization and translation validation.

The [last admitted language specification](https://github.com/aabaa/mizar-evo/tree/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en) and [Batch 19A decisions](https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/design/spec_phase4_19a_decisions.md) record the baseline. The Foundation proposal follows the [owner correction on sethood and membership](https://github.com/aabaa/mizar-evo/issues/32) as specified in the [approved #33 design](https://github.com/aabaa/mizar-evo/blob/5e1d429ed1ef6654bcad767369b020c870c42dbe/doc/design/spec_32_tg_membership.md). That draft still awaits integration and admission. Source contracts remain open.

## Initial status

Repository bootstrap only. Phase 4 does not authorize library implementation or confer proof, coverage or release credit. Initial native development begins only after owner authorization under the reconciled Phase 5 plan. First shared vertical targets are an elementary subset-transitivity proof and a genuine Boolean executable Algorithm; no fixture-specific acceptance or invented axioms. Preserve source provenance and the native-writing/derivative-material separation policy. Native material in Base is MIT-licensed (see [LICENSE](LICENSE)); reference-derived results must identify the pinned source and item, original supporting results must be identified as original, and copied or translated legacy MML material must not be included in the MIT corpus. No derivative material is currently included.

Base does not add a fourth release gate. Release evaluation pins compatible revisions of all four repositories. Mathematical content supplied by Base may count once toward the existing MML coverage inventory, with actual evidence; applicable prerequisites and assurance remain in the existing independent validation scope.
