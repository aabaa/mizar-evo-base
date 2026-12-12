# Foundation (planned package)

Shared mathematical foundation for Mizar Evolution. This directory records the planned package role; it is not yet a Cargo package or an accepted mathematical library.

## Scope and dependencies

- TG-based foundations; elementary set membership, subsets and set operations, relations, functions, equality, and the basic logical and mathematical results required by consumers.
- Shared mathematical definitions of Boolean, Nat, Integer and the elementary finite collections and interfaces needed by Stdlib and the initial MML/Formal work. Exact definition ownership and module boundaries follow reviewed dependency and specification requirements; no second executable-only mathematical domain.
- No dependency on Stdlib, MML, Formal or application-specific theories. Keep visibility, notation, registrations and imports as narrow as practical. Do not move advanced results into Foundation merely because they mention a foundational type.

## First delivery

An actual source-level subset-transitivity proof, with membership, quantified reasoning, genuine authorized premises and cross-module citation. Follow the approved M1a/M1b/M1c processor and independent-assurance milestones; development evidence, strict acceptance and independent correspondence are distinct. Initial work must use the reviewed language specification and the approved Phase 4/5 contracts, without unproved additions to the foundation, artificial evidence or fixture-specific acceptance.

Every object is a mathematical TG set. Static `object` and `set` types remain distinct. The [Foundation design proposal](design.md) explains how to distinguish primitive membership from another predicate written `in`, justify Boolean values and check the first two consumers.

## Status

Documentation only. Exact Cargo package name, source module layout, mathematical foundation correspondence and compatible revision pins are not yet frozen. No axioms, definitions, accepted proofs or G2/G3 credit are registered here. See the [repository scope](../README.md) and [Batch 19A decisions](https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/design/spec_phase4_19a_decisions.md).
