# The quotient by membership in B

[MembershipEquivalenceQuotient](src/membership_quotient.miz#L18-L39)
constructs a partition of any set A using a second arbitrary set B.
Write I = A ∩ B and D = A ∖ B. The quotient Q consists of exactly
the nonempty members of the unordered pair {I, D}.

| I | D | Candidate pair | Quotient Q |
| --- | --- | --- | --- |
| Empty | Empty | {∅} | ∅ |
| Inhabited | Empty | {A, ∅} | {A} |
| Empty | Inhabited | {∅, A} | {A} |
| Inhabited | Inhabited | {I, D} | {I, D} |

[Coverage and disjointness](src/membership_quotient.miz#L59-L96)
explain the cases. Each x in A lies on exactly one side and witnesses
that this side belongs to Q. Neither side contains a point outside A.
Thus both sides are empty exactly when A is empty. If just one survives,
it equals A. If both survive, disjointness makes them distinct.

## Construction

The [private witnesses](src/membership_quotient.miz#L4-L16) use the
[Separation derivation](interface.json) with explicit bounds. First
select the elements of A outside B. Then form the [unordered pair](src/relations.miz#L8-L12)
of the [intersection](src/relations.miz#L1-L6) and this difference.
Keep z in that pair precisely when some set C equals z and has a member.
Writing C explicitly supplies the set type required on the right of
membership. At each separation the partial identity on qualifying
inputs is functional by equality. The membership law tests every object,
so extensionality determines Q uniquely.

## Class identity

For C in Q and x in C the [row formula](src/membership_quotient.miz#L99-L112) is

    y ∈ C  ⇔  x ∈ A and y ∈ A and (x ∈ B ⇔ y ∈ B).

This is the [fixed class law](src/membership_class.miz#L4-L9).
On A × A the two [rectangle tests](src/membership_equivalence.miz#L6-L11)
at (x,y) test x ∈ B and y ∈ B respectively. Outside that square the
row is false. Consequently Q contains every row represented in A,
and every block has such a representative. A point outside A gives
the empty row, which never belongs to Q.

For C, F in Q with x in C and y in F, the
[identity criterion](src/membership_quotient.miz#L114-L130) gives
C = F exactly when x and y agree on membership in B. Taking x = y
shows that two blocks with a common member coincide.

This original Base result imports only `base.relations`. Its private
difference description matches [Base #24](https://github.com/aabaa/mizar-evo-base/blob/1273f579204f42d63d8f2c67558b2b1c5a478113/foundation/src/relative_complement.miz#L8-L12).
No earlier theorem or proof is imported. The isolated source comparison
passed at processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
Formal admission and independent certification remain open.
