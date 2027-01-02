# One rectangular completion with mandatory points

[RequiredPointsBoxCompletion](src/required_points_box_completion.miz#L108-L118)
is an original Base result for N9M13. Write $R=I\times J$, $S=K\times L$
and $T=(I\cup K)\times(J\cup L)$. Require actual witnesses in both gaps

$$
(a,b)\in(I\setminus K)\times(L\setminus J),\qquad
(c,d)\in(K\setminus I)\times(J\setminus L).
$$

Supply any $Z\subseteq T$, possibly empty. A single added box $D=X\times Y$
must cover $T$ together with $R,S$ and must itself contain every point of $Z$.
The least axes under inclusion are

$$
U=(I\triangle K)\cup\pi_1 Z,\qquad
V=(J\triangle L)\cup\pi_2 Z.
$$

For $M=U\times V$ and any protected point set $B$,

$$
\exists X,Y\quad
T\subseteq R\cup S\cup (X\times Y),\quad
Z\subseteq X\times Y,\quad (X\times Y)\cap B=\varnothing
\quad\Longleftrightarrow\quad M\cap B=\varnothing.
$$

As in #221, the article takes $U,V,M$ with their exact membership laws.
Box membership, containment of point sets and avoidance are tested at
ordered pairs. The proof shows $M\subseteq T$ even when competing boxes
may extend outside $T$. The test works in particular for #221's
$B\subseteq R\cup S$. It needs no restriction on $B$ because it tests
the entire minimum box. Neither gap may be dropped.

## Why the two projections matter

Take $I=\{1,3\}$, $K=\{2,3\}$, $J=\{p,r\}$ and $L=\{q,r\}$.
The missing pairs are $(1,q)$ and $(2,p)$. Protect $(3,r)$.
The old minimum $\{1,2\}\times\{p,q\}$ avoids it. Either $(3,p)$ or
$(1,r)$ can be required alone. Requiring both forces row 3 and column
$r$, so the new minimum hits the protected pair even though $Z$ misses it.

The saved results contain no equivalent claim. #206 and #221 recover the
case $Z=\varnothing$. #263 fixes the columns, and N11M10 adds a column
to a successful fixed choice. N10M07 starts with two allowable completions.
Here the input $Z$ can be sparse and neither axis is fixed.

## Proof and dependencies

The six common files leave one article slot. The proof derives the
needed implications locally from the definitions in
[#206 SingleRectangularPatch](https://github.com/aabaa/mizar-evo-base/blob/c72a2b686e1b526a17c280a7d691dcb3327614d8/foundation/src/single_rectangular_patch.miz#L88-L98)
and [#221 ProtectedBoxOverlap](https://github.com/aabaa/mizar-evo-base/blob/dc00baf6e4c873bfbb4a916e3df72d43fb65cdf5/foundation/src/protected_box_overlap.miz#L103-L119).

* [Coverage](src/required_points_box_completion.miz#L236-L269) uses
  #206's patch test and [Missing](src/required_points_box_completion.miz#L132-L148).
  Every missing pair belongs to the old patch, which the enlarged axes contain.
* [Bounds](src/required_points_box_completion.miz#L164-L233) use the
  hypothesis on $Z$ to put each projection inside its axis union.
  [Ends and Required](src/required_points_box_completion.miz#L271-L309)
  use each required pair as the two projection witnesses. The first
  projection uses the existing DomainDef from #232, lines 6–10.
  The second uses [GraphRangeDef](src/relations.miz#L27-L31).
* [Least](src/required_points_box_completion.miz#L311-L385) rederives
  #206's necessary axis inclusions using #221 lines 181–248. Coverage
  forces both gaps into $D$. Pair each exclusive row with $b$ or $d$
  and each exclusive column with $a$ or $c$.
  [Entry through Axes](src/required_points_box_completion.miz#L387-L456)
  use $Z\subseteq D$ and the projection argument of #232 lines 243–274
  to add the two remaining inclusions.
* The equivalence is proved in two directions.
  [Include and Necessary](src/required_points_box_completion.miz#L458-L493)
  give $M\subseteq D$ for every candidate and transfer #221's avoidance
  condition from $D$ to $M$.
  [Sufficient](src/required_points_box_completion.miz#L495-L508)
  supplies $U,V,M$ as the three witnesses whenever $M$ avoids $B$.

## Comparison

The single locked offline verification on processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` exited 0 with empty stderr.
All seven SHA-256 hashes matched before and after. The six common inputs
matched Base `966bd357269e7e20ad62211fa444f634ef034749`. The article hash
was `e9cf3af4ab57b632b7170ad08db4fe3f28c6c8566d687788054317fcc511e145`.
Static accounting found 117 justifications with at most six atoms each.
The processor reports no runtime atom count.

```json
{"command":"verify","error":null,"kind":"command_finished","schema_version":1,"success":true}
```

A supplemental three-by-three enumeration checked 83,520 choices of
$I,J,K,L,Z$ with both gaps witnessed, all 64 candidate axis pairs and
all 512 protected sets per choice. Formal admission remains open.
