# Reversing a relation on a specified set

[SquareConverseWitnesses](src/square_converse.miz) constructs two sets
from arbitrary sets R and A. Write xRy for (x,y) ∈ R. The witnesses are

    T = R ∩ (A × A)
    D = { (y,x) ∈ A × A | xRy }.

The conclusion gives T by equality, bounds D by A × A and proves
xTy iff yDx for all objects x and y. The bound matters. Agreement on
ordered pairs alone would allow extra nonpairs in D. The input R may
contain nonpairs or edges outside the square.

## What reversal does to a failure

Each row gives two implications proved for individual tuples.

| Law | Failure in T | Corresponding failure in D |
| --- | --- | --- |
| Reflexivity on A | x ∈ A and no xTx | x ∈ A and no xDx |
| Transitivity | xTy and yTz but no xTz | zDy and yDx but no zDx |
| Antisymmetry | xTy and yTx with x ≠ y | yDx and xDy with x ≠ y |

For a path, the last leg becomes the first and its middle point stays
fixed. Reversing twice recovers the original triple, even if x = z.
In that case a missing shortcut is a missing loop. A loop by itself
never violates antisymmetry.

The positive edges in the last two rows already place every point in A.
Reflexivity needs an explicit carrier. For example, if A contains a and b
and the only edge is (a,a), b witnesses failure in both graphs even though
it appears in neither graph. Thus the three laws on A hold for T exactly
when they hold for D, by absence of the respective failures.

## Construction and scope

The only imports are `base.relations` and `base.subset`. The two private
clauses from the Base BoundedInverse candidate (7ac2f1ef) describe a
filter on a given set G. The predicate tests whether some edge of R
reverses to the proposed member p. For fixed R, partial Replacement on G
returns p itself when that test holds. Equality gives functionality and
extensionality gives uniqueness, as in the separation argument in
[interface.json](interface.json). Here G is the square itself. There is
no first-coordinate bound on R and no dependency on an inverse theorem.

At (y,x), Kuratowski pair injectivity identifies the product coordinates
as y,x and the source edge coordinates as x,y. The result is the same
endpoint and edge test as for (x,y) in T. This proves the exchange law
used throughout the proof.

This is original Base support. The reference context is Mizar 8.1.15,
MML 5.106.1517, WELLORD1 D6 and RELAT_2 D1, D4, D8. The converse
registrations at RELAT_2 lines 335–344, 744–754 and 794–809 use the
relation field and RELAT_1 D7 and T21. This proof supplies no field
bridge, registration, well-order, numeric representation or MML credit.
Declaration admission remains pending.
