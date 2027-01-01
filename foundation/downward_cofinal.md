# MX2 · Detecting cofinality with downward-closed regions

[DownwardCofinalDetection](src/downward_cofinal.miz#L65) uses a strict
partial order on A and supplied sets C ⊆ U ⊆ A. As in
[Base #171](https://github.com/aabaa/mizar-evo-base/pull/171)
(`0fd6653`), C is cofinal when each u in U belongs to C or has a strict
successor in C. Write u < x for `ordered_pair(u,x) in R`.

## When a region must contain all of U

Supply H ⊆ U closed under predecessors in U. If C is cofinal and C ⊆ H,
then U ⊆ H. Indeed, for x in U, either x belongs to C or some y in C
satisfies x < y. The first case puts x in H directly. In the second,
y belongs to H, so downward closure puts x in H. Thus if the whole of U
is prohibited, no such H can contain C.

## Which tests suffice for the converse

For each u in U, [outside_cone](src/downward_cofinal.miz#L39) tests a
point x by requiring x in U, x ≠ u and no edge u < x. This includes
incomparable points. The predicate omits u and is downward closed. If
x < y and y passes the test, either x = u or u < x would imply u < y,
in the latter case by transitivity.

[detects_whole](src/downward_cofinal.miz#L60) requires, for each u in U,
that if every member of C passes this test then every member of U
passes it. An uncovered u would make all members of C pass, yet u itself
fails. Hence C is cofinal. The theorem quantifies over supplied sets and
individual points only. No test set or family of sets is constructed.

One supplied H cannot establish the converse. For 0 < 1 with U = H =
{0,1} and C = {0}, H contains all of U but C misses 1. The test at 1
accepts 0 and excludes 1. When U is empty, both the coverage requirement
and the tests are vacuous.

## Verification scope

The first and only locked, offline comparison succeeded on processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. Its seven inputs were this
module and the two Cargo manifests, lockfile, Foundation lib.rs,
relations.miz and subset.miz from Base `966bd35`. Static review counted
at most six atoms per justification across 36 steps. A separate finite
check covered 87,163 choices of strict order, U, C and downward H on
labelled carriers through size four. Independent admission remains open.
