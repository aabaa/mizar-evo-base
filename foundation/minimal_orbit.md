# The least invariant subset of a finite self-map

[MinimalOrbit](src/minimal_orbit.miz#L26-L34) isolates the orbit construction
and its two endpoints from the original #901 hand proof. The only hypotheses
are `finite_sequence(F,n,n)` and `i in n`. Order preservation is unnecessary
until one tries to prove that an endpoint is fixed.

Separate inside n by the test that x belongs to every invariant D ⊆ n
containing i. The test holds at i. If it holds at x and F contains the row
(x,y), then y belongs to each such D by invariance. The
[range law](src/relations.miz#L27-L31) and
[sequence bound](src/finite.miz#L9-L11) also put y in n. This proves closure
for arbitrary object coordinates. The test gives inclusion in every such D,
so the cut is least, and any other least set agrees by mutual inclusion.
Since i witnesses nonemptiness, [naturality](src/ordinals.miz#L22-L29)
gives both extrema of this same cut.

The construction uses [bounded Separation](interface.json#L19). It needs
no induction, successor, prefix or new axiom. For example, exchanging the
two members of 2 gives the entire ordinal as either orbit, with neither
endpoint fixed. The fixed-point projection remains outside this result.

## Isolated comparison

Base `e6f80405d0c8a9e8ca6a8f63244619139fd054d4` supplied only subset,
relations, ordinals, graphs and finite. The client qualifies four imports
with `base.`. The statement and proof are unchanged. The two uses of
`FiniteSequenceDef` each expose five sequence clauses and the seed.
The proof specializes each guarded implication separately.

The one new `b909a5faba5cb31877c17e0d6f6359db3972eb55` comparison returned
exit 0, JSON verify success and empty stderr in 0.49 s wall time, with
35,644 KiB peak RSS. The #60 procedure used CPU 6, 55 CPU seconds, 59 wall
seconds, 2 GiB address space and isolated locked/offline metadata. No build
or solver ran. This checks the isolated client only. Owner-module verification
and formal admission remain pending. All prior HOLD/STOP/NO-RETEST decisions
stand, including both #884 branches.

A separate finite check compared the intersection with direct iteration
for all 50,070 self-maps on ordinals 0 through 6. All 296,675 keys agreed,
including 158,748 with no fixed point in their orbit.

| Frozen material | SHA-256 |
| --- | --- |
| #901 hand proof | `f952143b09caaa1e22438c9db8d3aa90219881580e0a9d3bba0f4f7becc57962` |
| Statement | `aef14e090844fb6fbc974bf462d78b5863cce317229c953a569c39d9883ff916` |
| Tested client | `fdf4848de8b64a2726df97aeb4e84726d8564c56c6adcfe9b9da01359cc9dd3b` |
| Comparison input manifest | `6d0d1d56d61668a3c2313080e7b4070c9dfc30f2fe7febf0a5c7a15a212cdf57` |
| Evidence archive | `9a01fd28325b38ab3353bf0e92c72b9fc39f54df1ca2bc6a0f0970322b4ed95f` |
