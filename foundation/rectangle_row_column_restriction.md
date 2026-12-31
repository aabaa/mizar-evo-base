# B80 · Rectangularity under row and column restriction

[RectangleRowColumnRestriction](src/rectangle_row_column_restriction.miz#L22)
is an original Base draft. For $R\subseteq A\times B$, write
$R[U,V]=R\cap(U\times V)$. A relation $S$ is rectangular if
$aSb$, $cSb$ and $cSd$ together imply $aSd$.

1. If $R$ is rectangular, then $R[U,V]$ is rectangular for every
   $U\subseteq A$ and $V\subseteq B$.
2. If $R[\{x,z\},\{y,w\}]$ is rectangular for every $x,z\in A$ and
   $y,w\in B$, then $R$ is rectangular.

The second condition tests the entire restricted relation each time.
The choices come from the original carriers and may repeat. For example,
$x=z$ selects just one row. Empty restrictions satisfy the corner rule
vacuously. If either original carrier is empty, there are no choices to
test and $R$ is empty.

## Proof

[Inheritance](src/rectangle_row_column_restriction.miz#L55).
Three edges in the restriction are edges in $R$, so completion gives
$(a,d)\in R$. The first edge places $a$ in $U$ and the last places $d$
in $V$. Thus $(a,d)$ belongs to the same restriction.

[Recovery](src/rectangle_row_column_restriction.miz#L111).
Given $xRy$, $zRy$ and $zRw$, the bound on $R$ places $x,z$ in $A$
and $y,w$ in $B$. All three edges survive together in
$R[\{x,z\},\{y,w\}]$. Its corner rule gives $(x,w)$ there, hence in $R$.
In particular, any missing corner would already be visible on those
rows and columns.

## Scope and evidence

The proof imports only Base `relations` and `subset`. It cites their
definitions, two predicates defined here and local claims. The screen
covered 318 saved comparisons in 75 series. B76 concerns equal or disjoint
rows, converse and overlap. B79 concerns the converse triple product.
Earlier product cuts concern properties such as composition and containment.
No equivalent obligation was found. All prior STOPs remain in force.

The single scoped comparison 001 used locked, offline metadata and
verification with the fixed six-atom limit. Both commands exited 0 with
empty stderr. Verification returned `success=true`. All seven inputs
matched before and after both stages.

| Record | Value |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement SHA-256 | `718772fe3b9ac1f17211ad986b4a0f00eaea7fc8e9805ac507fb83b031ccf8b7` |
| Module SHA-256 | `cabdcc190ea2eb88afc539c855eeb916af1796060af682a2708cfc9d87d94379` |

A separate finite check enumerated all 74,963 relations for carrier sizes
zero through four. It checked 681,157 restrictions of the 3,499 rectangular
relations and 18,036,658 ordered choices of two rows and two columns across
all relations. Every nonrectangular relation had a failing choice.

Local draft pending independent review. No earlier proof replay, Kernel
or pin change, formal Gate execution or admission.
