# Classes determined by membership

[MembershipEquivalenceClass](src/membership_class.miz#L11-L29) constructs
a unique set C for any sets A and B and any object x. For every object y,

    y ∈ C  ⇔  x ∈ A and y ∈ A and (x ∈ B ⇔ y ∈ B).

| Representative x | Set C |
| --- | --- |
| Outside A | ∅ |
| In both A and B | A ∩ B |
| In A and outside B | A ∖ B |

The theorem states the last case by its exact membership law. It also
proves that x belongs to C exactly when x belongs to A. Every z in C
can replace x in the displayed law. Indeed, z belongs to A and agrees
with x on membership in B, so testing y against z gives the same answer
for every y. Thus any two classes with a common member coincide.

## Construction and connection to the relation

The [private witness](src/membership_class.miz#L4-L9) uses
[Separation](interface.json) on A with x and B fixed and the condition
`x ∈ A and (x ∈ B ⇔ y ∈ B)`. The underlying partial identity sends
each qualifying y to y, so any two outputs for that input are equal.
Extensionality identifies every set satisfying the displayed law with
this witness, including when A is empty.

The [row proof](src/membership_class.miz#L34-L42) uses the test in
[MembershipEquivalenceDef](src/membership_equivalence.miz#L6-L11) with
p replaced by the ordered pair (x,y). The [pair and product definitions](src/relations.miz#L8-L25)
give (x,y) ∈ A × A exactly when both coordinates belong to A. Under
that condition, membership in B × A tests x ∈ B and membership in A × B
tests y ∈ B. Outside the square the whole test fails. This proves the
row formula directly, including the case where both B tests fail.

This original Base module imports only `base.relations`. The private
relation and the earlier largest-relation theorem stay in their own
module. The isolated source comparison passed at processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. Formal admission and
independent certification remain open.
