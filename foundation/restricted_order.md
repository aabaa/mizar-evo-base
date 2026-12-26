# Order tests on a square restriction

[RestrictedOrderTests](src/restricted_order.miz) is an original X-REL
prerequisite for restricting an order to a set of indices. It takes any
sets R and A and constructs one set

    T = set_intersection(R,cartesian_product(A,A)).

Write xRy for membership of the ordered pair (x,y) in R. Then xTy holds
exactly when x and y belong to A and xRy holds. The product also excludes
nonpairs. No domain, field, relation type or order assumption is needed.

The theorem proves both directions of each row for the very same objects.

| Failure in T, tested on all objects | Equivalent failure in R on A |
| --- | --- |
| xTy and yTz but no xTz | x,y,z ∈ A and xRy and yRz but no xRz |
| xTy and yTx with x ≠ y | x,y ∈ A and xRy and yRx with x ≠ y |

When the first failure occurs, the two edges place x and z in A.
Consequently any closing edge in R would also be in T. This step needs
both endpoints. Conversely, the square retains both legs of every path
inside A, and intersecting with R cannot add a closing edge. For the
second row, the two directions of the edge have the same endpoint bounds.
The distinctness test leaves loops alone.

Absence of the first kind of witness is transitivity. Absence of the
second is antisymmetry. Each law on A for R is therefore equivalent to
the unrestricted edge law for T. This covers empty A and coincident
path endpoints. It gives no converse outside A. For example, on three
distinct points let R contain just (a,b) and (b,c). Restricting to
{a,b} removes the failure at (a,b,c).

## Scope and provenance

The sole import is the existing Base relations module. Its declarations
remain candidates for admission. The ordered pair is the parent's
Kuratowski construction. No new definition or registration is used.

Reference context is Mizar 8.1.15, MML 5.106.1517, archive SHA-256
`2ca6aa03a8a19aa1d96e4d80c15e32b59bd789c9aff7b0ca9168834c468e8637`.
RELAT_2 D4 and D8 concern a specified set, while D12 and D16 use the
field. WELLORD1 D6 gives the square restriction. T17 and T18 start
with a transitive or antisymmetric relation and preserve the respective
property. This native proof works directly with violations on a chosen
set. It does not formalize the field correspondence, establish a
well-order, supply a numeric representation or claim MML credit.
