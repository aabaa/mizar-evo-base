# Maximality in a subset of a product

[PB3](src/coordinate_maximality.miz) is an original Base result. Let
U ⊆ A × B and (a, b) ∈ U. Read R and S as the
two upward order relations. A strict improvement is a weakly larger value
that differs from the original. In the product, at least one coordinate
must change and both must be weakly larger.

* **MaximalCoordinatesGiveProductMaximal** compares each coordinate only
  with values that occur in U. Any competing pair witnesses the occurrence
  of both its coordinates, so neither can strictly improve.
* **RectangularProductMaximalGivesMaximalCoordinates** assumes that every
  appearing first value can be paired in U with every appearing second
  value. If x appears first, test (x,b). If y appears second, test (a,y).
  The proof uses reflexivity only at (a, a) ∈ R and (b, b) ∈ S.

Unlike the full product in #138 M15, even a rectangular U can omit values
from either ambient carrier. Neither direction requires a supremum or a
dominance condition on two subsets. The module uses predicates for
occurrence and comparison, with no projection sets or product order graph.

## Supplement — failure without closure

Use the usual order on both copies of {0, 1, 2}. Take
U = {(1, 1), (2, 0), (0, 2)}. The point (1, 1) is maximal in U because
(2, 0) is smaller in the second coordinate and (0, 2) is smaller in the
first. Yet 2 appears in each coordinate, so both coordinates fail
maximality among appearing values. Both missing pairs (2, 1) and (1, 2) would improve
(1, 1). This example is outside the native proof.

## Verification

The first native `mizar verify --locked --offline --message-format json`
run succeeded with processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`
and the existing six-atom limit. The isolated package contained the PB3
module and six unchanged files from Base `966bd357269e7e20ad62211fa444f634ef034749` —
the workspace manifest and lockfile, the Foundation manifest, `lib.rs`,
`relations.miz` and `subset.miz`.
