# When do two reflexive completions coincide?

[ReflexiveCompletionReversal](src/reflexive_completion_reversal.miz#L115)
is an original Base result for [N4M10, item 10](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8291966916).
Let $R,S\subseteq A\times A$ be transitive and antisymmetric. For each
distinct $x,y\in A$, suppose $R$ contains at least one direction between
them iff $S$ does. Write $I$ for the identity on $A$ and supply

$$
P=I\cup R,\qquad Q=I\cup S,\qquad H=P\cap Q.
$$

All three are partial orders. Write $C_T(x,y)$ for $xTy\lor yTx$.
For distinct points the [loss criterion](src/reflexive_completion_reversal.miz#L108) is

$$
C_R(x,y)\land\neg C_H(x,y)
\quad\Longleftrightarrow\quad
(xRy\land ySx)\lor(yRx\land xSy).
$$

**There are no such reversals iff $P=Q$.** The original loops can
differ. For example, on $A=\{a,b\}$ take $R=\{(a,b)\}$ and
$S=\{(a,b),(b,b)\}$. Both completions give the same two-point order.
Changing $(a,b)$ to $(b,a)$ in $S$ leaves the support unchanged but
reduces $H$ to $I$. An unsupported pair remains incomparable throughout,
so it contributes no loss. On an empty or singleton carrier there is no
distinct pair to test and both completions equal $I$.

## Where the earlier results enter

The comparison imports only Base relations and subset. The required
arguments from the two published sources are derived locally.

| Published source and conditions | Inference in the new proof |
| --- | --- |
| [#136, lines 5–23 and 31–61](https://github.com/aabaa/mizar-evo-base/blob/46d5121549a4c042795116daf7e594fec686e4db/foundation/src/reflexive_completion.miz#L5) specifies the identity on **every** object, union membership and the order laws. | [Lines 5–68](src/reflexive_completion_reversal.miz#L5) retain those definitions and require the square bound, transitivity and antisymmetry for each input. [Lines 129–190](src/reflexive_completion_reversal.miz#L129) decode the diagonal and bound $I$ by the square. |
| [#136, lines 183–276 and 326–390](https://github.com/aabaa/mizar-evo-base/blob/46d5121549a4c042795116daf7e594fec686e4db/foundation/src/reflexive_completion.miz#L183) proves the preorder laws and preserves off-diagonal directions. | [Completion, lines 193–340](src/reflexive_completion_reversal.miz#L193) contracts identity steps, composes two original steps and uses antisymmetry away from equality. [Lines 424–518](src/reflexive_completion_reversal.miz#L424) apply this argument to both supplied unions. |
| [#146, lines 7–17, 40–82 and 144–163](https://github.com/aabaa/mizar-evo-base/blob/fdf91086a32a0bf2e999df412f7810cd9914517d/foundation/src/orientation_tests.miz#L7) identifies support via the empty probe. | [Lines 76–83](src/reflexive_completion_reversal.miz#L76) compare emptiness only at distinct carrier points. [Lines 342–422](src/reflexive_completion_reversal.miz#L342) construct the probe, test both slots and derive $C_R\leftrightarrow C_S$. [Lines 637–659](src/reflexive_completion_reversal.miz#L637) use this agreement and both antisymmetry laws. A nonempty probe has exactly one occupied direction in each relation. Fullness agreement needs no extra assumption. |

## From directions to equality

[Lines 520–603](src/reflexive_completion_reversal.miz#L520) derive the
intersection order laws. A path in $H$ composes in both orders. Every
carrier loop belongs to both, and antisymmetry follows from $P$ alone.

[Lines 605–727](src/reflexive_completion_reversal.miz#L605) show that a
proper edge belongs to $H$ exactly when it occurs in both original
relations. On a supported pair the two single directions either agree
and survive, or oppose one another and both disappear. Agreement of the
forward membership bits is equivalent to absence of a reversal, also
when both probes are empty. Completion preserves those bits.

[Lines 729–854](src/reflexive_completion_reversal.miz#L729) use the
completed loop laws for equal coordinates and the direction test for
unequal coordinates. The two square bounds let the proof pass from
ordered pairs to arbitrary members before applying extensionality.
Conversely, equality of the completed sets forces agreement in each
direction and rules out every reversal.

## Scope and evidence

The local duplicate screen covered 867 statements under 693 names.
TotalOrderIntersection treats orders in which every pair is comparable.
CommonOrientation starts with partial orders and studies chains and
antichains. ReflexiveSymmetricMeet adds reverse edges. Here the two
inputs may lack different loops, and equality concerns their reflexive
completions. The screen makes no global novelty claim.

The sole locked, offline comparison used Base
`966bd357269e7e20ad62211fa444f634ef034749` and processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. It returned exit 0,
JSON success and empty stderr. The seven input hashes were unchanged.
The static count covered 152 justifications with at most six atoms each.

A separate enumeration on labelled carriers of sizes zero through four
checked 343,189 ordered pairs of relations with matching support.
The completions coincided for 53,662 pairs with unequal originals.
Independent saved audit is pending. No formal admission is claimed.
