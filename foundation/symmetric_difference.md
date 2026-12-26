# Symmetric difference and the unique remaining part

[SymmetricDifferencePartition](src/symmetric_difference.miz) takes sets
A, B and a supplied carrier C with A ⊆ C and B ⊆ C. It constructs a set
D ⊆ C and proves, for every object x,

    x ∈ D  ⇔  (x ∈ A and x ∉ B) or (x ∈ B and x ∉ A)
    x ∈ B  ⇔  (x ∈ A and x ∉ D) or (x ∈ D and x ∉ A)

The first test determines D uniquely among all sets. Thus changing the
carrier while keeping both inclusions leaves D unchanged. The second
test expresses cancellation, A △ (A △ B) = B. Here △ abbreviates the
membership test in the theorem.

The same D gives a disjoint cover of A. Set I = A ∩ B and R = A ∩ D
using the [existing intersection](src/relations.miz). Every member of
A lies in exactly one of I and R, and neither part contains anything
outside A. **R is the unique set that completes I to this cover.** For
any proposed part V, coverage forces it to contain every member of A
outside I. Disjointness excludes I and coverage excludes objects outside
A. Hence V agrees with R on every object and [extensionality](src/extensionality.miz)
gives equality. Either part may be empty.

For example, take A = {a,b}, B = {b,c} and C = {a,b,c,d} with distinct
objects. Then D = {a,c}, I = {b} and R = {a}. The extra carrier member d
never enters D. The member c of D lies outside A and never enters R.

## Construction and comparison scope

The private description `disagreement(C,A,B)` filters C by the first
test. In the [Foundation derivation of Separation](interface.json), use
the partial relation sending y to x when y = x and the two membership
answers for x differ. Equality makes the output unique whenever it
exists. Substitution in the image law gives the bounded description.
Each way of differing implies membership in C by one of the two given
inclusions, so the proof removes C from the final test.

This original X-BASE result uses the existing bounded description support
in isolated comparison scope. It supplies no common carrier, adds no
public operation or inference rule, and claims no MML credit. Declaration
admission and independent certification remain open.
