# Reversing one majority comparison

[MajorityAdjacentReversal](src/majority_adjacent_reversal.miz#L129) is an
original Base candidate for N11M03. Fix three total orders on the same
set A. Each includes the diagonal. On distinct points write x → y when
at least two of the three orders contain (x,y). The votes count positions
in the triple, so two or all three orders may coincide.

Suppose this strict majority M is transitive and a → b. The
[edited relation](src/majority_adjacent_reversal.miz#L90) is
$F=(M\setminus\{(a,b)\})\cup\{(b,a)\}$.
All three orders stay fixed. The following conditions are equivalent.

* F is transitive.
* F has no directed triangle.
* There is no c with a → c → b in M.

Each intermediate c gives the new cycle a → c → b → a in F. For example,
if all three voters rank a before c before b, reversing just the majority
comparison of a and b creates this cycle. Reversing a → c instead preserves
transitivity. The proof requires no finiteness assumption.

## Dependency on Base #273

The source of [MajorityOrderTriangles](https://github.com/aabaa/mizar-evo-base/blob/d57df21b7524e0d398ed47add4c817a7cc993d4f/foundation/src/majority_order_triangles.miz#L162)
has SHA-256 `824ea31c116fc4cd77b0eb88c3b534219959862e241e1395dad4d2b7ebbe8bd1`.
The seven comparison inputs allow a single proof module alongside six shared
files. This module derives the needed parts of #273 locally.

* [Lines 2–89](src/majority_adjacent_reversal.miz#L2) retain #273 lines
  2–49, 74–88, 106–123 and 130–136. In particular the three orders are
  reflexive, antisymmetric, transitive, total on distinct points and
  contained in A × A. The strict majority explicitly excludes the diagonal.
* [Tournament](src/majority_adjacent_reversal.miz#L195) uses the direction
  argument of #273 lines 284–350. For a distinct pair each voter chooses
  one direction, so exactly one direction wins.
* [Original](src/majority_adjacent_reversal.miz#L269) retains the proof
  of #273 lines 412–503. [OldFree](src/majority_adjacent_reversal.miz#L368)
  applies that criterion to the supplied transitivity of M. It rules out
  both an old copy of the witness at line 451 and every triangle carried
  back to M at line 560.
* [Bridge](src/majority_adjacent_reversal.miz#L390) identifies exactly
  the triangles of F ordered as (a,c,b). The sides through an intermediate
  c survive since c differs from both endpoints. Conversely, neither side
  can be b → a. [Witness](src/majority_adjacent_reversal.miz#L439) supplies
  (a,c,b) explicitly. Triangle freedom therefore excludes every intermediate.
* [OldSide](src/majority_adjacent_reversal.miz#L488) assumes the gap is
  empty. A triangle of F cannot close with b → a by Bridge. Applying
  this to the three rotations in [Transfer](src/majority_adjacent_reversal.miz#L521)
  puts all its edges in M, contradicting OldFree.
* [OnCarrier and NewTournament](src/majority_adjacent_reversal.miz#L572)
  prove that F still relates only distinct points of A and chooses exactly
  one direction per distinct pair. These are precisely the properties used
  in the [path argument](src/majority_adjacent_reversal.miz#L620) of #273.
  The endpoints of any two successive edges are distinct, so the missing
  shortcut is equivalent to a closing edge. Lines 666–719 apply both
  directions of this criterion to F and combine it with the triangle
  calculation. No step assumes that F is a new voting outcome.
