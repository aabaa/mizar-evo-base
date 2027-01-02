# When two individually redundant boxes matter together

[TwoBoxRemoval](src/two_box_removal.miz#L281) is an original Base candidate for N10M11.
Use two total orders and their coordinatewise product order. Write the three
nonempty closed boxes as
$X=[a,b]×[g,h]$, $Y=[c,d]×[i,j]$ and $Z=[e,f]×[k,l]$.
Each pair intersects. The three overlap witnesses may differ.

Keep X and specify Y and Z for removal. The labels are arbitrary.
Let $C=(X∩Y)∩Z$. The two [single-removal hypotheses](src/two_box_removal.miz#L289)
say $C=X∩Z$ and $C=X∩Y$, respectively, with the factors reordered in the
first test. Joint removal leaves X. Since $C⊆X$, inequality means strict enlargement.

**Joint removal enlarges the intersection exactly when at least one row holds.**
Each applicable row supplies the indicated member of $X∖C$.

| Boundary | Shared extreme and strictly looser survivor | New point |
| --- | --- | --- |
| [Left](src/two_box_removal.miz#L2863) | $a<c=e$ | $(a,g)$ |
| [Right](src/two_box_removal.miz#L2884) | $d=f<b$ | $(b,h)$ |
| [Bottom](src/two_box_removal.miz#L2917) | $g<i=k$ | $(a,g)$ |
| [Top](src/two_box_removal.miz#L2938) | $j=l<h$ | $(b,h)$ |

[Both corners](src/two_box_removal.miz#L2628) belong to X by endpoint membership
and the product law. The strict comparison in each row puts that coordinate
outside Y, which suffices to miss C. The [point predicate](src/two_box_removal.miz#L259)
tests membership in the actual sets. The construction also works for singleton
axes and needs no interior points.

## Dependence on the single-removal criterion

The comparison imports only relations and subset. The proof derives the needed
results locally from the published Base sources
[#234](https://github.com/aabaa/mizar-evo-base/blob/11fcc072c8e8ef630ec3cbda54ecec858b80f2b2/foundation/src/product_three_intervals.miz#L233)
and [#248](https://github.com/aabaa/mizar-evo-base/blob/49d0a965609d4efdda06f2667af4916d8d08b2af/foundation/src/three_box_essential_bound.miz#L418).
The order, box and pairwise overlap premises are identical. The private axis
result keeps the common point and strict test. The saved source comparison
lists the exact shared definitions and adapted conclusion.

1. [Axis](src/two_box_removal.miz#L296) uses #234's retained endpoint test
   [at line 1186](src/two_box_removal.miz#L1186). A retained endpoint escapes
   the third interval exactly when that box alone imposes a strictly tighter
   end. [Designated](src/two_box_removal.miz#L2024) combines both axis tests
   using the factorization of the boxes, the projected overlaps and cancellation
   of inhabited products. This gives the equivalence in #248's EssentialTestDef.
2. [NoY and NoZ](src/two_box_removal.miz#L2539) apply that equivalence to
   $(X,Z,Y)$ and $(X,Y,Z)$. The unchanged intersections rule out any strict
   unique boundary of Y or Z.
3. [Joint](src/two_box_removal.miz#L2671) applies the same proved law to
   $(X,X,Y)$. The lower corner witnesses the self-overlap. Since $X∩X=X$
   and $C=X∩Y$, this test detects exactly whether any boundary of Y is
   stricter than the corresponding boundary of X.
4. For example, suppose $a<c$. If $e<c$, Y alone wins the left boundary.
   If $c<e$, transitivity gives $a<e$, so Z alone wins it. Both are excluded
   by step 2. Totality and antisymmetry give $c=e$. The converse follows
   directly from the row. [TieLower and TieUpper](src/two_box_removal.miz#L2375)
   implement both directions for the two orientations. [AxisA](src/two_box_removal.miz#L2726)
   and [AxisB](src/two_box_removal.miz#L2786) use both exclusions on all four
   boundaries, yielding the [criterion](src/two_box_removal.miz#L2846).

## Comparison record

The sole initial locked offline comparison used Base
`966bd357269e7e20ad62211fa444f634ef034749` and processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. It exited 0 with success true,
null error and empty stderr. All seven input files and the executable retained
their hashes. The module SHA-256 is
`997bea79c39aeede667fb00d54b5f7c42f126551438a7a71955a136179bd34e9`.

The supplementary static check covered 560 justifications with a maximum
estimate of six atoms. The verifier did not emit a per-step atom trace.
On pairs of chains of sizes one through four, 76,176 of 313,600 ordered
pairwise-intersecting triples satisfied both single-removal hypotheses.
Of these, 36,176 enlarged and 40,000 stayed unchanged. All 16 boundary
patterns occurred, with 45,264 applicable corner checks.

Comparison closed. Independent review and formal admission remain pending.
