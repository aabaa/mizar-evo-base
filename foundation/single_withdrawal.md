# Withdrawing one candidate from a family of additions

[SingleWithdrawal](src/single_withdrawal.miz#L134) addresses
[N4M03 in Formal #39](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8291936260).
Supply G, H ⊆ I × J and two forbidden boxes K₁ × L₁ and K₂ × L₂.
A group is safe if every ordered cross of two members, including a member
with itself, belongs to I × J and avoids both boxes. Assume G is safe
and every member of H can be added to G alone.

Two distinct members of H [clash](src/single_withdrawal.miz#L113)
when adding them together to G fails for at least one box. For p ∈ H,

**G ∪ (H ∖ {p}) is safe iff p is an endpoint of every clash in H.**

Given one clash, only its two endpoints need testing. Two clashes with
no common endpoint rule out a single withdrawal. With no clashes, every
p ∈ H works. This includes singleton H. Empty H offers no withdrawal.

[RemainingDef](src/single_withdrawal.miz#L80) keeps membership in G
unconditional. If p also belongs to G it stays in the group. The
[endpoint test](src/single_withdrawal.miz#L93) compares whole ordered
pairs. No difference set, union object or graph needs to be constructed.

## Proof and exact dependencies

Both donor articles have parent Base `966bd357269e7e20ad62211fa444f634ef034749`.
They are outside the comparison imports. The proof uses their definitions
and derives the required pairwise equivalence locally.

1. [#209's individual conditions](https://github.com/aabaa/mizar-evo-base/blob/e2a0ad912333e1794d9affe2b99081f28d37041f/foundation/src/safe_additions.miz#L115-L120)
   give base safety, allowedness of each H point and both ways of mixing
   with G. [Each and Separate](src/single_withdrawal.miz#L167-L193)
   use the [donor derivation](https://github.com/aabaa/mizar-evo-base/blob/e2a0ad912333e1794d9affe2b99081f28d37041f/foundation/src/safe_additions.miz#L272-L298)
   to obtain the separate tests for any two H members.
2. [Pairwise](src/single_withdrawal.miz#L153-L301) specializes
   [#209's union and pair tests](https://github.com/aabaa/mizar-evo-base/blob/e2a0ad912333e1794d9affe2b99081f28d37041f/foundation/src/safe_additions.miz#L138-L160)
   to the remaining candidates. For each box, safety supplies both
   crosses of every surviving pair, completing
   [#195's joint test](https://github.com/aabaa/mizar-evo-base/blob/e8e0f1cfeac51ae2c0159d434e60639998b308cf/foundation/src/joint_insertion.miz#L72-L88)
   in [Necessity](src/single_withdrawal.miz#L196-L222).
   Conversely [WithBase](src/single_withdrawal.miz#L225-L246)
   protects either order whenever one source is in G. For two surviving
   H sources (a,b), (c,d), the cross (a,d) is the first point if b = d.
   Otherwise they are distinct and the [joint test supplies the cross](src/single_withdrawal.miz#L270-L294).
3. [Classification](src/single_withdrawal.miz#L303-L393) applies
   Pairwise twice with the same p. Any clash missing p would survive
   and violate one of those tests. Conversely, if p meets every clash,
   every distinct pair missing p passes both tests.
4. [Endpoints](src/single_withdrawal.miz#L395-L412) specializes the
   criterion to a fixed clash. [Disjoint](src/single_withdrawal.miz#L414-L443)
   applies it twice and exhibits p as a shared endpoint if withdrawal works.

The disjointness implication has no converse. Take G empty and H the
three diagonal points on {0,1,2}. Forbid {0} × {1,2} and {1} × {2}.
Every point works alone. Every pair clashes, so any two clashes share
an endpoint, yet whichever point is withdrawn the other two still clash.

## Comparison and scope

The pre-comparison duplicate and STOP screen searched 4,750 local records.
#203 removes a member of the original group using separate row or column
tests for each box. Here G stays fixed and the test concerns incidence
with all clashes among candidates. RX1 concerns global coordinate
exchange. FT and MR1/2 concern coverage and repairs of output gaps.
No completed or stopped equivalent was found.

The published trees and archived inputs matched the Git heads linked
above. The #195 archive embedded in #209 also matched the supplied copy.

| Base PR | Article SHA-256 | Comparison archive SHA-256 |
|---|---|---|
| #209 | `95cb45b52bebf3c0a1acf776a65877007943e1cecb1461201cb906b2d70ea37a` | `291af9013f5d528ef381044653a6c35f19470c31682eda7cbb84534019a571ee` |
| #195 | `142cec1c883f7cd69b5fa9992aad523c7b6c84c967da6eec891bf51a82fa2338` | `f83a1ba7d92b68196454f378808ee34fda92562cb42af485dbae366897793e45` |

The sole `mizar verify --locked --offline --message-format json`
comparison on `b909a5faba5cb31877c17e0d6f6359db3972eb55` exited 0
with JSON success and empty stderr. All seven inputs and native tools
retained their hashes. The single root imports `.relations` and `.subset`.
Both imports, lib.rs, both Cargo manifests and Cargo.lock matched Base.
Static checks counted 78 justifications, ten at the six-atom limit.
The article SHA-256 is
`d387e47027be300ec3c4d9a2fed00f966e746552795eebfac77e0db4a73d284d`.
Independent saved-evidence audit and formal admission remain pending.

A separate finite supplement used I = J = {0,1,2}, all ordered pairs
of boxes including repeats, all G and all eligible nonempty H. Direct
cross checks agreed with the clash criterion on 288,935,982 withdrawals,
including 143,257,752 with p ∈ G. Of 66,278,658 families, 65,397,882
were clash-free. Among families with clashes, 369,180 had two solutions,
430,614 had one and 80,982 had none. The last count includes 80,046
families with disjoint clashes and 936 with pairwise intersecting clashes.
