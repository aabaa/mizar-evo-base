# Adding a family of individually safe points

[SafeAdditions](src/safe_additions.miz#L152) proves
[N3M06 from Formal #39](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8290531160).
Supply G, H ⊆ I × J and two forbidden boxes Kᵢ × Lᵢ. A group is
compatible when every ordered cross of its points lies in I × J and
avoids both boxes. Taking a point twice tests the point itself.
Assume G is compatible and adding any one member of H to G preserves
compatibility.

**G ∪ H is compatible iff every two distinct members of H can be added
to G together.** If the union fails, there are two members of H and one
box for which G avoids both prohibited coordinate sets, but each member
forces a different direction. In fact the members differ in both
coordinates.

[The union test](src/safe_additions.miz#L122) ranges over all sources
in either group. The pair test uses the same H for both boxes, so the
conjunction of its two universal tests checks both boxes on every
distinct pair. No union object, enumeration, disjointness, finiteness
or fresh point is required. The [base safety premise](src/safe_additions.miz#L115)
matters when H is empty. Then both pair tests are vacuous and the union
is G. For a singleton the individual test covers the whole union.

## Proof and dependencies

The two archived articles are outside Base `966bd35`. The proof uses
their saved definitions and derives the needed implications locally.
Fix one box K × L. Write R(A) if every row of A avoids K and C(A) if
every column avoids L.

1. [Separate and Necessity](src/safe_additions.miz#L268) apply the
   individual tests to any two H members. Compatibility supplies the
   remaining crosses in both source orders. This gives
   [#195's joint test](https://github.com/aabaa/mizar-evo-base/blob/e8e0f1cfeac51ae2c0159d434e60639998b308cf/foundation/src/joint_insertion.miz#L72).
2. [HitRule](src/safe_additions.miz#L167) and
   [SBR](src/safe_additions.miz#L328) derive the
   [#195 conflict implication](https://github.com/aabaa/mizar-evo-base/blob/e8e0f1cfeac51ae2c0159d434e60639998b308cf/foundation/src/joint_insertion.miz#L285)
   in the order of the hit. Suppose (a,b), (c,d) ∈ H with a ∈ K and
   d ∈ L. The first point mixes safely with G, forcing C(G). The
   second forces R(G). Individual allowedness gives b ∉ L and c ∉ K.
   Thus (a,b) allows only the column direction, (c,d) only the row
   direction, and (a,d) prevents joint insertion.
3. [Forced](src/safe_additions.miz#L384) adapts the
   [#192 directed witness argument](https://github.com/aabaa/mizar-evo-base/blob/be3a1dde11f4b18398daa2b3181c50ba428a4079/foundation/src/two_safe_groups.miz#L211)
   with both sources in H. If C(H) fails, any K-row in H would have
   to mix with an L-column in H. The preceding implication supplies
   [a conflict on those very sources](src/safe_additions.miz#L410).
   The proof takes their four coordinates only under membership and
   hit hypotheses. Consequently either a passing pair test or absence
   of a conflict implies R(H) ∨ C(H).
4. [Clearances](src/safe_additions.miz#L209) applies HitRule to a
   group mixing with G. With G itself this gives R(G) ∨ C(G).
   With H it gives R(H) ∨ C(G) and R(G) ∨ C(H).
   [Shared](src/safe_additions.miz#L452) now uses the
   [#192 common-direction criterion](https://github.com/aabaa/mizar-evo-base/blob/be3a1dde11f4b18398daa2b3181c50ba428a4079/foundation/src/two_safe_groups.miz#L313)
   with the newly derived H condition. The four disjunctions imply
   (R(G) ∧ R(H)) ∨ (C(G) ∧ C(H)). [Protect](src/safe_additions.miz#L477)
   uses that direction and the original outer bounds on each source
   to protect every ordered cross in the union. This proves sufficiency
   and, by contraposition, the failure witness.

[BoxOne and BoxTwo](src/safe_additions.miz#L540) keep the choices
independent. For example take I = J = {0,1,2,3}, G = {(3,3)} and
H = {(0,2),(2,0),(1,2),(2,1)}. Forbid (0,0) and (1,1) as singleton
boxes. All four points work individually. The first two conflict
only for the first box and the last two only for the second.

## Comparison evidence

The prior-work screen covered 4,437 local records. RX1 concerns global
coordinate exchange, N2M09 concerns deletion, #195 fixes two points and
#192 starts with two internally safe groups. Here the candidate family
may fail internally and the theorem finds the offending pair. No
duplicate or stopped equivalent was found. The saved articles and notes
matched the exact Git heads linked above.

| Base PR | Article SHA-256 | Archive SHA-256 |
|---|---|---|
| #195 | `142cec1c883f7cd69b5fa9992aad523c7b6c84c967da6eec891bf51a82fa2338` | `f83a1ba7d92b68196454f378808ee34fda92562cb42af485dbae366897793e45` |
| #192 | `1158a3f0bdad7bf01858c3005fe4443993095625727f3e0ebe6f4c62550c33f1` | `9b21f405a58a1aa46eee271596aa428d6e7f241e1bc8e8f02683e775ec3cf804` |

The first and only `mizar verify --locked --offline --message-format json`
comparison on `b909a5faba5cb31877c17e0d6f6359db3972eb55` returned exit 0,
JSON success and empty stderr. The sole root imports .relations and
.subset. Both imports, lib.rs, both Cargo manifests and Cargo.lock
matched Base `966bd357269e7e20ad62211fa444f634ef034749`. The article
SHA-256 is `95cb45b52bebf3c0a1acf776a65877007943e1cecb1461201cb906b2d70ea37a`.
All seven inputs and native tool hashes were unchanged. Static inspection
counted 113 justifications, 11 at the six-atom maximum. Independent
saved-evidence review and formal admission remain pending.

A separate finite check used I = J = {0,1,2}, all subsets G and H,
and all ordered pairs of boxes, including repeated boxes. It tested
compatibility by direct ordered crosses and counted box pairs by
multiplicity. Of 66,521,683 cases satisfying the premises, 880,776
failed, including 838,476 with at least three candidates. Each failure
had the specified witness. All 243,025 empty-H cases and 1,730,034
singleton-H cases passed.
