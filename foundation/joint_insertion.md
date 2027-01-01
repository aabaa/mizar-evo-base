# When two individually safe insertions conflict

[JointInsertion](src/joint_insertion.miz#L110) proves
[SBR from Formal #39](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8289102925).
Supply G ⊆ I × J, two forbidden boxes Kᵢ × Lᵢ, and points p = (a,b)
and q = (c,d). For each box, all points of G and all their internal
crosses are allowed. Both p and q are allowed and each mixes safely
with every member of G. Allowed means inside I × J and outside that box.

**Joint addition fails iff at least one box contains (a,d) or (c,b).**
For each such box, G is safe in both coordinate directions and the
two points permit opposite single directions. The converse holds for
that very box. The boxes may coincide or overlap.

## From the saved conditions to the proof

Fix one box K × L. Write R when every first coordinate in G avoids K,
and C when every second coordinate avoids L. The two earlier articles
lie outside the fixed Base revision. The proof uses their original
predicate definitions and derives the following steps locally.

1. [#187, SB2](https://github.com/aabaa/mizar-evo-base/blob/ea4635d29b996af18e00b42477813156bea83120/foundation/src/two_exclusions.miz#L343)
   supplies the singleton criterion. [HitRule](src/joint_insertion.miz#L126)
   derives u ∈ K ⇒ C and v ∈ L ⇒ R from the two crosses with (u,v).
   Applied to members of G this gives R or C by internal safety.
   For an allowed point, [Singleton](src/joint_insertion.miz#L213)
   therefore gives (R ∧ u ∉ K) ∨ (C ∧ v ∉ L). The proof uses this
   implication twice, in First and Second. Each point preserves at
   least one direction available to G.
2. [#192, SG1](https://github.com/aabaa/mizar-evo-base/blob/be3a1dde11f4b18398daa2b3181c50ba428a4079/foundation/src/two_safe_groups.miz#L313)
   requires a common direction per box. The two individual extensions
   have row conditions R ∧ a ∉ K and R ∧ c ∉ K, and column conditions
   C ∧ b ∉ L and C ∧ d ∉ L. [Shared and SG1](src/joint_insertion.miz#L285)
   derive the specialization directly. When the points share a direction,
   either G permits it or both points must retain the other direction.
   [PairTest](src/joint_insertion.miz#L261) equates sharing a direction
   with safety of both remaining crosses, using the original outer bounds.
   Together these give the joint test

   $$
   (R \land a \notin K \land c \notin K)
   \lor (C \land b \notin L \land d \notin L).
   $$

3. [Missing and Split](src/joint_insertion.miz#L292) identify the conflict.
   Each point retains a nonempty subset of the two possible directions.
   If these subsets are disjoint, each is a singleton and together they
   exhaust both directions. Hence G permits both. If (a,d) is forbidden,
   p loses the row direction and q loses the column direction. Their
   individual tests force C and R respectively. Conversely, with both
   directions available to G, those exact losses force a ∈ K and d ∈ L.
   Interchanging p and q gives the other case.

| Forbidden mix | G | p permits | q permits |
|---|---|---|---|
| (a,d) | R and C | Column only | Row only |
| (c,b) | R and C | Row only | Column only |

[OneBox is applied twice](src/joint_insertion.miz#L299), keeping each
witness tied to its own box. For example, take I = J = {0,1,2},
G = {(2,2)}, p = (0,1), q = (1,0) and forbid the singleton boxes at
(0,0) and (1,1). Both insertions work separately. The first mix hits
the first box and the reverse mix hits the second. The same example
works for empty G, where R and C hold vacuously. The only local
[take](src/joint_insertion.miz#L190) uses x under the hypotheses
(x,y) ∈ G and x ∈ K. No nonemptiness, freshness or distinctness is
assumed. No extension set is constructed.

## Comparison record

The local statement, source and stopped-task search found no prior
joint insertion classification. RX1 concerns global exchange. SB2
handles one insertion, and SG1/2 compare two supplied groups. SBR
identifies the conflict and both directions of the characterization
relative to a shared G. The archived sources and notes matched the
exact PR heads and independent audit copies.

| Source | Article SHA-256 | Saved archive SHA-256 |
|---|---|---|
| #187 | `2bc2c038d2eda28b798c745136f701449a0ba393533fef756aebdf97ed6122f5` | `72aaaedfc3c379bbcbfa887587dff5a2657705c9cce2d8953f191608303079c1` |
| #192 | `1158a3f0bdad7bf01858c3005fe4443993095625727f3e0ebe6f4c62550c33f1` | `9b21f405a58a1aa46eee271596aa428d6e7f241e1bc8e8f02683e775ec3cf804` |

Under the [owner's comparison limits](https://github.com/aabaa/mizar-evo/issues/30#issuecomment-8289118180),
the sole root imported .relations and .subset. Both imports, lib.rs,
both Cargo manifests and Cargo.lock matched Base
`966bd357269e7e20ad62211fa444f634ef034749`. The new article SHA-256 is
`142cec1c883f7cd69b5fa9992aad523c7b6c84c967da6eec891bf51a82fa2338`.
Static inspection counted 52 justifications with at most six atoms each.
The first and only `mizar verify --locked --offline --message-format json`
comparison on `b909a5faba5cb31877c17e0d6f6359db3972eb55` returned exit 0,
JSON success and empty stderr. All seven inputs and native tool hashes
were unchanged. Independent audit and formal admission remain pending.

## Separate finite supplement

On three coordinate values, the supplement tested all ordered crosses
directly. It counted ordered pairs of valid boxes and weighted unused
coordinates by the possible choices of I and J. Among 25,851,546 cases
meeting the premises, 218,232 failed jointly. Of 979,200 cases with
empty G, 73,728 failed. Both boxes failed in 16,920 cases overall,
including 4,680 with opposite orientations.
