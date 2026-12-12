# Stdlib (planned package)

Shared executable library for Mizar Evolution. This directory records the planned package role; it is not yet a Cargo package or a usable runtime library.

## Scope and dependencies

- Depend on Foundation, not on MML or Formal. Use the same mathematical definitions and admitted contracts as Foundation; executable representations do not create duplicate mathematical types.
- Initial targets include Boolean and exact Nat/Integer operations, Option, Result, Tuple, finite sequences, Array, Set and Map, and basic search, sorting and set operations as required by consumers. These are scope targets, not frozen signatures, aliases or implementation claims. Exact arithmetic, rational and further representation scope follow the approved processor design.
- Reuse Rust core/alloc/std and suitable crates and thin Native Bindings. Preserve read/move, immutable mathematical values, mandatory checks, and representation/effect/safety correspondence. Native implementations and ordinary Rust typing alone are not mathematical proof. Follow the approved E2/E4/E5 and evidence policies for each applicable guarantee.

## First delivery

A genuine terminating Boolean identity Algorithm exercising both Boolean values and representative variants through the actual Rust backend and ordinary host API, followed by source-level branches, assignment and calls. Add genuine by-computation acceptance and independent E5 checking through the approved processor milestones. Later exact arithmetic, data operations and native adapters follow their real prerequisites.

## Status

Documentation only. Exact package name, module layout, APIs, binding metadata and revision pins remain implementation-contract work. No algorithms, native adapters, proof evidence or execution results are registered here. See the [repository scope](../README.md), [Foundation](../foundation/README.md) and [Batch 19A decisions](https://github.com/aabaa/mizar-evo/blob/34ce7334ca03d3fa4f9d90aced431e5952d76b77/doc/design/spec_phase4_19a_decisions.md).
