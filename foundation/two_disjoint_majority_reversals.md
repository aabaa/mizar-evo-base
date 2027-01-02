# Two disjoint majority reversals

[TwoDisjointMajorityReversals](src/two_disjoint_majority_reversals.miz#L179)
is an original Base candidate for N12M03. Let three total orders on A
vote on each distinct pair. Write x → y when at least two orders put x
before y. The voters may agree everywhere. Assume this strict majority M
is transitive and contains a → b and c → d, with four distinct endpoints.

Reverse both comparisons in M, keeping all three voters fixed.
**The two application orders give the same relation. It is transitive
exactly when neither original pair has an intermediate point.** Thus
there must be no t with a → t → b and no u with c → u → d in M.
The statement allows infinite carriers.

For example, in a → b → c → d with all forward comparisons, reversing
(a,b) and (c,d) gives b → a → d → c. Reversing (a,d) and (b,c)
instead leaves the cycle a → b → d → a. The intermediate b can itself
be an endpoint of the other edit. Disjointness matters. On a → b → c,
reversing both adjacent pairs with shared endpoint b creates a cycle
because a → c remains.

## Definitions and parent results

The seven inputs leave room for one proof module. It derives the parent
results locally under their original hypotheses.

* [Lines 2–128](src/two_disjoint_majority_reversals.miz#L2) retain the
  definitions from [#288, N11M03](https://github.com/aabaa/mizar-evo-base/blob/bffb09e71b021365fbb7070d3e9d7d9749d0ca97/foundation/src/majority_adjacent_reversal.miz#L2).
  The voter orders contain their diagonals. The strict direction requires
  distinct members of A. Hence each supplied edge has unequal endpoints,
  and the two outside-pair hypotheses supply the four cross inequalities.
  The original intermediate and adjacency predicates are unchanged.
* [Lines 129–177](src/two_disjoint_majority_reversals.miz#L129) define
  the second edit by removing (c,d) and inserting (d,c) in the result
  of the first. The theorem expresses equality by agreement on every
  ordered pair of objects. Each step predicate says that two consecutive
  edges imply the shortcut on that particular triple.
* [Lines 188–416](src/two_disjoint_majority_reversals.miz#L188) retain
  #288 lines 137–365, including the tournament argument and the
  [#273 triangle criterion](https://github.com/aabaa/mizar-evo-base/blob/d57df21b7524e0d398ed47add4c817a7cc993d4f/foundation/src/majority_order_triangles.miz#L412).
  Original at line 320 turns transitivity into triangle freedom at
  line 435. OldFree is used at lines 514 and 623.
* [OneEdge](src/two_disjoint_majority_reversals.miz#L419) takes the
  hypotheses of #288 lines 131 and 366–367. ReversalLaw retains the
  three conclusions of lines 132–136 and the proof from lines 368–719.
  Line 784 extracts the equivalence between single-edit transitivity
  and original adjacency. [FirstTest and SecondTest](src/two_disjoint_majority_reversals.miz#L801)
  instantiate it at lines 806 and 819, both on M. This avoids assuming
  that an edited relation is itself a vote.

## What the second reversal changes

N11M03 concerns one edit. Here the additional question is whether a
second edit can repair a failure of transitivity or introduce a failure
that neither edit alone would cause.

1. [Split and Commute](src/two_disjoint_majority_reversals.miz#L829)
   show that each point lies outside at least one pair. Hence a comparison
   can be changed by at most one edit. Expanding both compositions at
   line 891 proves equality even when both gaps contain points.
2. [Side and Reduce](src/two_disjoint_majority_reversals.miz#L896)
   consider a triple on which each side has a vertex outside the first
   pair. The first edit agrees with M on all three sides, so its
   transitivity implication holds. The two edits together agree there
   with the second edit alone.
3. [Local](src/two_disjoint_majority_reversals.miz#L1007) proves that
   one of the two pairs must satisfy that condition. Otherwise each
   would occupy at least two of the three positions, impossible by
   disjointness. Line 1026 covers even repeated vertices. Commutation
   allows either pair to be considered first. Line 1054 concludes that
   the double-edit implication is equivalent to the conjunction of
   the two single-edit implications on the same triple.
4. [Necessary and Sufficient](src/two_disjoint_majority_reversals.miz#L1058)
   quantify that equivalence over all triples. [Line 1139](src/two_disjoint_majority_reversals.miz#L1139)
   uses both one-edge tests to replace the two transitivity conditions
   by original adjacency. Line 1141 combines this with commutation.
