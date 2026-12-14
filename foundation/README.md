# Foundation

Shared mathematical foundation for Mizar Evolution, packaged as dependency-free `base` 0.1.0; mathematical declaration admission remains pending.

## Scope and dependencies

- TG-based foundations; elementary set membership, subsets and set operations, relations, functions, equality, and the basic logical and mathematical results required by consumers.
- Shared mathematical definitions of Boolean, Nat, Integer and the elementary finite collections and interfaces needed by Stdlib and the initial MML/Formal work. Exact definition ownership and module boundaries follow reviewed dependency and specification requirements; no second executable-only mathematical domain.
- No dependency on Stdlib, MML, Formal or application-specific theories. Keep visibility, notation, registrations and imports as narrow as practical. Do not move advanced results into Foundation merely because they mention a foundational type.

## First delivery

The [subset-transitivity pilot](design.md#subset-transitivity) proves `SubsetTrans` by `SubsetDef` locally for M-SEQ and M1a. At M1b a second module imports the admitted definition and proves the same theorem under strict policy. M1c independently checks that importing client. Each stage needs its own evidence under the admitted specification and approved contracts. No unproved additions to the foundation, artificial evidence or fixture-specific acceptance.

Every object is a mathematical TG set. Static `object` and `set` types remain distinct. The [Foundation design proposal](design.md) explains how to distinguish primitive membership from another predicate written `in`, justify Boolean values and check the first two consumers.

Import `base.subset` or `base.boolean` explicitly; only the processor prelude `core` is implicit. These are ordinary package roots under the [Owner namespace decision](https://github.com/aabaa/mizar-evo/issues/62).
