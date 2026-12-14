# Stdlib (planned package)

The Mizar-facing `std` executable library for Mizar Evolution. This directory records the planned package role; it is not yet a Cargo package or a usable runtime library.

## Scope and dependencies

- Depend on `base`, not on MML or Formal. Use the same mathematical definitions and admitted contracts as Foundation; executable representations do not create duplicate mathematical types.
- Initial targets include Boolean and exact Nat/Integer operations, Option, Result, Tuple, finite sequences, Array, Set and Map, and basic search, sorting and set operations as required by consumers. These are scope targets, not frozen signatures, aliases or implementation claims. Exact arithmetic, rational and further representation scope follow the approved processor design.
- Reuse Rust core/alloc/std and suitable crates and thin Native Bindings. Preserve read/move, immutable mathematical values, mandatory checks, and representation/effect/safety correspondence. Native implementations and ordinary Rust typing alone are not mathematical proof. Follow the approved E2/E4/E5 and evidence policies for each applicable guarantee.

## First delivery

A genuine terminating Boolean identity Algorithm exercising both Boolean values and representative variants through the actual Rust backend and ordinary host API, followed by source-level branches, assignment and calls. Add genuine by-computation acceptance and independent E5 checking through the approved processor milestones. Later exact arithmetic, data operations and native adapters follow their real prerequisites.

See the proposed [Boolean identity checks](../foundation/design.md#boolean-identity) and [staged handoffs](../foundation/design.md#staged-handoffs) for the boundary between Foundation mappings and Stdlib acceptance.

## Status

Documentation only. Re-export selected public `base` declarations with their original resolved identities so a client importing the relevant `std` module needs no redundant direct `base` import. Use existing `impl` rules for executable functors and retain static rejection of missing executable implementations. Before implementation, check coexistence with Rust’s `std` and select Cargo package, crate and dependency names through existing mechanisms; no Rust crate named `std` is required. The optional `std.prelude` module is deferred; neither item blocks X-BASE. Module layout, APIs, binding metadata and revision pins remain implementation-contract work. No algorithms, native adapters, proof evidence or execution results are registered here. See the [repository scope](../README.md), [Foundation](../foundation/README.md) and [Batch 19A decisions](https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/design/spec_phase4_19a_decisions.md).
