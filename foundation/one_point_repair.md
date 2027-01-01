# One-point repair under two exclusions

[OnePointRepair](src/one_point_repair.miz#L81) answers
[N2M09 in Formal #39](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8289282210).
Supply a group G ⊆ I × J. Each of its points avoids both forbidden
boxes Kᵢ × Lᵢ. Internal compatibility requires both mixed points
(a,y) and (x,b) from any two members (a,b), (x,y) to be allowed.
The mixed points need not belong to G.

**A point p ∈ G repairs G exactly when it passes the following test
for each box independently.** Every member with row in Kᵢ equals p,
or every member with column in Lᵢ equals p. Equality compares the
whole ordered pair. Two points sharing a row still count separately.

For one box, let R and C denote the members of G hitting its row and
column factors respectively. The [candidate test](src/one_point_repair.miz#L47)
says R ⊆ {p} or C ⊆ {p}. These are descriptions of members of G.
The article uses point predicates throughout, including for deletion.

| Hits for one box | Possible removals from G |
|---|---|
| Either side empty | Any member |
| Both sides singletons | Either of the two points |
| One singleton, the other with at least two points | Only the singleton's point |
| Both sides with at least two points | None |

Individual permission makes R and C disjoint. For empty G there is
no point to remove. For a singleton, deleting its member leaves no
source pair to check.

## Proof and dependencies

The fixed Base revision contains neither prior article. The proof uses
their exact definitions of `point_allowed` and `allowed_group`, plus
`source_points` from #192. It derives the needed crossing laws locally.

1. [#192, OneWay](https://github.com/aabaa/mizar-evo-base/blob/be3a1dde11f4b18398daa2b3181c50ba428a4079/foundation/src/two_safe_groups.miz#L103)
   tests a row from one source against a column from another.
   [Survivors](src/one_point_repair.miz#L19) takes both sources in G
   and excludes p from each position. In [Necessary](src/one_point_repair.miz#L105),
   if a row hit (a,b) survives, every column hit (x,y) must equal p.
   Otherwise (a,y) is forbidden. If the column test fails, this
   argument forces every row hit to equal p.
2. In [Sufficient](src/one_point_repair.miz#L145), permission of the
   original points supplies a ∈ I and y ∈ J. The chosen side gives
   a ∉ K or y ∉ L for any two survivors. [Swapping the sources](src/one_point_repair.miz#L192)
   proves safety of the reverse mix as well. This derives the
   [#187, SB1](https://github.com/aabaa/mizar-evo-base/blob/ea4635d29b996af18e00b42477813156bea83120/foundation/src/two_exclusions.miz#L369)
   uniform-side criterion on the remainder. [Classification](src/one_point_repair.miz#L210)
   applies it twice. The product premise ensures that every p ∈ G
   denotes a point. The crossing calculation gets its bounds directly
   from the individual permissions.
3. [Agreement](src/one_point_repair.miz#L232) assumes each box has a
   [unique candidate](src/one_point_repair.miz#L63) in G, say r and s.
   Classification forces any successful deletion p to equal r and s.
   Conversely, if r = s then r passes both tests and belongs to G.
   [The witness is r](src/one_point_repair.miz#L298). Thus a joint repair
   exists iff r = s. The argument covers distinct conditions without
   needing a distinctness premise.

For example, let I = J = {0,1,2} and G consist of the three diagonal
points. Forbid {0} × {1,2}. Only (0,0) clears the row hits, and no
deletion clears the column hits. A second box {1,2} × {0} forces
the same point by its column test. Changing that box to {0,2} × {1}
forces (1,1) instead and makes joint repair impossible.

## Scope and evidence

The local statement index, Base sources, task records and stopped
drafts yielded no equivalent objective. SB2 and SBR start with an
internally compatible group and test additions. SG1/2 compare two
internally safe groups. Here G can fail internally, and the proof
identifies which original member can remove all violations. RX1
concerns global exchange, N7 maximal rectangles, FT loss of coverage
at output gaps, and N2M02 newly shared attributes. No stopped result
was reopened or used as a premise.

The saved PR heads, source files and archives matched the local
originals and independent audit copies.

| Source | Article SHA-256 | Archive SHA-256 |
|---|---|---|
| #187 | `2bc2c038d2eda28b798c745136f701449a0ba393533fef756aebdf97ed6122f5` | `72aaaedfc3c379bbcbfa887587dff5a2657705c9cce2d8953f191608303079c1` |
| #192 | `1158a3f0bdad7bf01858c3005fe4443993095625727f3e0ebe6f4c62550c33f1` | `9b21f405a58a1aa46eee271596aa428d6e7f241e1bc8e8f02683e775ec3cf804` |

The sole isolated `mizar verify --locked --offline --message-format json`
comparison on processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`
returned exit 0, JSON success and empty stderr. The single root imports
`.relations` and `.subset`. Those sources, both Cargo manifests, Cargo.lock
and lib.rs matched Base `966bd357269e7e20ad62211fa444f634ef034749`.
All seven inputs and the native tools retained their hashes. Static
checks counted 58 justifications, three at the six-atom limit.
The new article's SHA-256 is
`463199b0300275bf630e0c052e2c1b4f3cbd454848d6f311b43268d2a4a959e9`.

A separate three-value enumeration compared direct mixed-point checks
with the deletion tests for 3,089,430 deletions across 1,457,707
group and box configurations, counting admissible outer bounds by
multiplicity. When distinct boxes both failed and each had a unique
candidate, 2,934 configurations forced the same point and 2,736 forced
different points. Independent audit and formal admission remain pending.
