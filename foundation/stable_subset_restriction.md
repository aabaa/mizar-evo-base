# Restricting an idempotent map to a stable subset

[StableSubsetRestriction](src/stable_subset_restriction.miz#L57) is an original
Base Draft comparison for [Formal #39, M4](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8212360607)
on [Base #90](https://github.com/aabaa/mizar-evo-base/pull/90) at
`57450459fc8ba44c3e7c044b5e119d836e2c13de`.

Let P be the graph of a total function on D with P² = P. Suppose U ⊆ D
and every P edge starting in U ends in U. The two witnesses are

    F = {y ∈ D | (y,y) ∈ P}
    R = P ∩ (U × U).

Then R is a total function on U, R² = R and **ran R = U ∩ F**.
The bound covers all members of R, excluding stray nonpairs. For arbitrary
objects x and y the exact row test is

    (x,y) ∈ R  ⇔  x ∈ U and (x,y) ∈ P.

## Proof

1. [Retaining rows](src/stable_subset_restriction.miz#L131). Forward
   closure supplies the second coordinate bound. Every key in U keeps
   its original output, and functionality descends from P.
2. [Keeping loops](src/stable_subset_restriction.miz#L227). Given an R edge
   x → z, factor the P edge as x → y → z. Functionality at x gives y = z.
   Since z ∈ U, the loop at z survives. This extends any R edge to two
   steps. Conversely, in an R path x → y → z the loop at y forces y = z.
3. [Image](src/stable_subset_restriction.miz#L336). Every output has a
   retained loop, so belongs to U and to the **original** fixed set F.
   Conversely every point of U ∩ F witnesses its own membership in ran R.
4. [Nested cuts](src/stable_subset_restriction.miz#L404). For any V ⊆ U,
   membership in V × V implies membership in U × U. Comparing all
   objects gives R ∩ (V × V) = P ∩ (V × V). This graph identity holds
   even if the second cut loses totality. For example, the constant
   map to 0 on {0,1} loses the row at 1 on cutting to {1}.
5. [Intersection](src/stable_subset_restriction.miz#L496). If V is also
   stable in D, an edge starting in W = U ∩ V stays in both sets.
   Applying the construction to W gives S = P ∩ (W × W), a total
   idempotent with ran S = W ∩ F and the same exact row test on W.
   Since W ⊆ U, restricting R to W gives this very S.

Empty D, U or W require no chosen point. The only private set description
separates fixed points within D. Both graph cuts use Base intersection
and Cartesian product directly.

## Scope and saved audit

The Cartesian square guard expands to #90's bound on all rows by
`SubsetDef` and `CartesianProductDef`. The path law and fixed-point
guard are unchanged. #90 handles global splitting, #91 commuting
composition and #92 comparison of supplied splittings. The earlier
domain cut (`4678c3b`), range envelope (`8f87d26`) and finite-chain
restriction (`15efb93`) address different conclusions. The order,
generator, adjoint, saturation and key-transport branches supply no
premises. Their STOP and no-retest decisions stand.

The exact public statement and plan were frozen before the first run.
The isolated package contained only the workspace and Base manifests,
lock, lib.rs, the two definition modules and this module. No old
standalone theorem was run. The 747 lines of #90 remain unchanged.

| Record | SHA-256 |
| --- | --- |
| Public statement | `d8a802972b402e9245f4f3b8263e60097987bf5edba955f39b960c0e6da4f4dd` |
| Proof plan | `3e7dd4cb9a1a26d4e545c7cfb8aeb4ab775a8840db35355b9e5f4c8f8100c924` |
| Complete module | `4162ef18d8b99c0c03e67a82a2f154200292d609854bc1df0cddc149bc3e9419` |
| Fixed comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

Saved provenance identifies processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
Locked offline metadata found only local Base 0.1.0 without dependencies.
The sole comparison ran `cargo-mizar-fixed mizar verify --locked --offline --message-format json`
with the six-atom limit unchanged. Run 001 exited 0 with success and
empty stderr. Verification ended there, with no repairs or diagnostic runs.

A separate read-only audit script rebuilt the public formula from its
mathematical clauses and checked the witnesses, parent, input hashes,
commands and raw result. Finite controls enumerated all 50,070 self-maps
on carriers of sizes 0 through 6. The 1,309 idempotents gave 37,325
stable restrictions, 471,315 nested cuts and 1,146,963 ordered pairs
of stable subsets, including 176,827 empty intersections. A second
count by fixed points and their fibers confirmed these totals.

Comparison only. No powerset, choice, added axiom, build, external solver,
ordinary admission, pin, signature, Kernel, TCB, HOLD or MML credit change.
