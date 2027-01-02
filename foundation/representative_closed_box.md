# When one closed box represents three

[RepresentativeClosedBox](src/representative_closed_box.miz#L305) is an original
Base candidate for N12M12. Take two total orders and their coordinatewise
product order. Let the nonempty closed boxes
$X=[a,b]×[g,h]$, $Y=[c,d]×[i,j]$ and $Z=[e,f]×[k,l]$ intersect pairwise.
The three overlaps may have different witnesses. Write $C=(X∩Y)∩Z$.

For each candidate, the [test](src/representative_closed_box.miz#L290) gives
three equivalent conditions. For X they are

1. Keeping X alone preserves the intersection, so $X=C$.
2. $X⊆Y$ and $X⊆Z$.
3. X attains all four bounds in the table.

| Bound | Attainment by X | Comparisons |
| --- | --- | --- |
| Left | $a=\max(a,c,e)$ | $c≤a$ and $e≤a$ |
| Right | $b=\min(b,d,f)$ | $b≤d$ and $b≤f$ |
| Bottom | $g=\max(g,i,k)$ | $i≤g$ and $k≤g$ |
| Top | $h=\min(h,j,l)$ | $h≤j$ and $h≤l$ |

[FourBoundsDef](src/representative_closed_box.miz#L277) uses
[AttainsAxisDef](src/representative_closed_box.miz#L270) and
[WithinDef](src/representative_closed_box.miz#L61) to express the comparisons.
Ties and singleton axes are allowed. There need not be a representative.
If several labels qualify, [their boxes are equal](src/representative_closed_box.miz#L297).

## Proof and predecessor use

The comparison imports only relations and subset. The proof rederives the
needed parts of [#248](https://github.com/aabaa/mizar-evo-base/blob/49d0a965609d4efdda06f2667af4916d8d08b2af/foundation/src/three_box_essential_bound.miz#L318)
and [#283](https://github.com/aabaa/mizar-evo-base/blob/14f8246d185e38d86f61402b1febbc617192d63c/foundation/src/two_box_removal.miz#L281)
locally. Both sources match the archived successful inputs. The seven common
premise lines are identical. The saved source comparison maps the reused
ranges and 31 and 36 unchanged definitions respectively.

* [Preservation implies containment](src/representative_closed_box.miz#L2993).
  Transfer membership from X to C, then project both intersections.
* [Containment implies attainment](src/representative_closed_box.miz#L3039).
  Ordered endpoints, reflexivity and the product law put
  [both corners](src/representative_closed_box.miz#L2780) $(a,g)$ and $(b,h)$
  in X. Transport both to Y and Z. [ReadEnds](src/representative_closed_box.miz#L2545)
  reads the lower comparison at the first corner and the upper comparison
  at the second. Lines 3072 and 3106 apply it to the two containing boxes.
* [Attainment implies preservation](src/representative_closed_box.miz#L3115).
  On each axis [Exclude](src/representative_closed_box.miz#L2605) rules out a
  strictly tighter end from either other box. This excludes both a unique
  winner and an improvement shared by Y and Z.

The last implication uses two different removal tests.

1. [Designated](src/representative_closed_box.miz#L2047) derives the
   single-removal equivalence of #248. Its axis proof tests the two retained
   endpoints at line 1209. Projected overlaps give inhabited intersections on
   both axes at lines 2194 and 2243, allowing product cancellation at 2319.
   [TestY and TestZ](src/representative_closed_box.miz#L2679) apply the result to
   $(X,Z,Y)$ and $(X,Y,Z)$. Excluding a unique winner therefore gives both
   single-removal equalities at lines 3158 and 3170.
2. [JointRemoval](src/representative_closed_box.miz#L2798) derives #283's
   conditional criterion. When both single removals preserve C, testing
   $(X,X,Y)$ at line 2841 compares X with $X∩Y=C$. With neither Y nor Z
   a unique winner, any improvement by Y must tie Z by totality and
   transitivity. Lines 2901, 2923, 2961 and 2983 handle the four orientations.
   Thus joint removal widens exactly on a shared improvement. Line 3176
   applies this criterion with the two derived equalities and no such tie.

[KeepX, KeepY and KeepZ](src/representative_closed_box.miz#L3242) rotate the
data and reverse the necessary overlap witnesses. Each pair of representatives
contains one another. [Mutual](src/representative_closed_box.miz#L3182) uses
extensionality at lines 3321, 3338 and 3355 to conclude equality for every pair.

## Limited comparison

The sole locked offline comparison used Base
`966bd357269e7e20ad62211fa444f634ef034749` and processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. It exited 0 with success true,
null error and empty stderr. All seven inputs and the executable retained
their hashes. The module SHA-256 is
`c80bc369c953ba271cdf77d68bad2b536da414f8cd93936c4fcbcc217680beb4`.

The supplementary static screen covered 634 justifications with a maximum
estimate of six atoms. The verifier supplied no per-step atom trace.
On pairs of chains of sizes one through four, enumeration checked 940,800
candidate choices across 313,600 ordered pairwise-intersecting triples.
The counts for zero, one, two and three representatives were 202,608,
102,384, 8,208 and 400 respectively.

Comparison closed. Independent audit and formal admission remain pending.
