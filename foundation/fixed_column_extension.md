# Adding one column to a protected rectangular completion

[FixedColumnExtension](src/fixed_column_extension.miz#L150-L170) is an original
Base result for N11M10. Let $R=I\times J$, $S=K\times L$ and
$B\subseteq R\cup S$. Require witnesses in **both** gaps

$$
(a,b)\in (I\setminus K)\times(L\setminus J),\qquad
(c,d)\in (K\setminus I)\times(J\setminus L).
$$

Supply a successful box $W\times Y$ with $W\subseteq I\cup K$. Together
with $R,S$ it covers $(I\cup K)\times(J\cup L)$ and the added box avoids
$B$. For a fresh column $y\notin Y$, write $Z=Y\cup\{y\}$ and
$P_y=\{x:(x,y)\in B\}$. The article calls this column $e$.

**Completion with columns $Z$ is possible exactly when**
$P_y\cap(I\triangle K)=\varnothing$. If $G$ is the old greatest allowed
row set, the new one is

$$
H=G\setminus P_y.
$$

The rows actually lost are $G\cap P_y$. The update always computes the
largest safe subset of $I\cup K$. When the test fails, no safe subset
covers both gaps. When it passes, $H\times Z$ works and every successful
row set lies in $H$. The old witness $W$ need not be greatest or remain
a solution.

For example, take $I=\{1,3\}$, $K=\{2,3\}$, $J=\{p,y\}$, $L=\{q,y\}$
and $Y=\{p,q\}$. The points $(1,q)$ and $(2,p)$ witness the gaps.
Protecting $(3,y)$ removes only row 3, leaving the solution
$\{1,2\}\times Z$. Protecting $(1,y)$ instead blocks every completion
because row 1 is required for $(1,q)$.

## Proof

* [Projection and the interval](src/fixed_column_extension.miz#L205-L492)
  force the rows $I\triangle K$ and columns $J\triangle L$ using the
  opposite coordinates of the two witnesses. For any fixed columns $T$,
  bounded success means $J\triangle L\subseteq T$ and the chosen rows
  contain $I\triangle K$ and lie inside the allowed rows for $T$.
* [Old success](src/fixed_column_extension.miz#L506-L559) supplies the
  column inclusion for $Y$ and hence $Z$. A protected point on a fresh
  column must have its column in $J\cap L$. Columns outside the union
  therefore leave the maximum unchanged.
* [Update](src/fixed_column_extension.miz#L561-L609) proves availability
  on $Z$ iff the row was available on $Y$ and has no protected point at
  $y$. [OldUpper and OldMaximum](src/fixed_column_extension.miz#L645-L676)
  show that $W\subseteq G$, that $I\triangle K\subseteq G$ and that $G$
  works. [NewLimit and TestColumn](src/fixed_column_extension.miz#L686-L750)
  then prove the allowed-row law for $H$ and the equivalence
  $I\triangle K\subseteq H\iff P_y\cap(I\triangle K)=\varnothing$.
* [Necessary and Maximum](src/fixed_column_extension.miz#L752-L796)
  give necessity for every successful pair $X,D$ and sufficiency by the
  explicit witnesses $H,N$ at line 789. As in #263, the set and product
  laws are supplied pointwise. In particular, the update takes $G,H,Z$
  with the indicated membership laws and attainment uses $N=H\times Z$.
  No separate set for $P_y$ or the symmetric difference is required.

The scope excludes simultaneous optimization of both axes and the N9M13
mandatory-point problem.

## Exact dependencies

The seven inputs leave one article slot. The proof retains the definitions
and derives the required consequences locally from the saved Base articles
[#221 ProtectedBoxOverlap](https://github.com/aabaa/mizar-evo-base/blob/dc00baf6e4c873bfbb4a916e3df72d43fb65cdf5/foundation/src/protected_box_overlap.miz#L103-L119)
and [#263 FixedAxisProtectedBox](https://github.com/aabaa/mizar-evo-base/blob/bbcc78d9b9a6c2b08f683ae79c9ccae855b87aa3/foundation/src/fixed_axis_protected_box.miz#L149-L168).

| Saved lines | Local lines | Inference |
| --- | --- | --- |
| #221 6–53, 56–61, 77–89, #263 6–68, 83–109, 116–139 | 6–119 | Exact box, gap, coverage, symmetric difference, protection, avoidance, availability, row bounds, solution and feasibility predicates. |
| #221 104–106, 128–144, 160–171, 189–204, 211–248, 253–259 | 151–153, 181–197, 206–217, 234–249, 282–320, 334–344 | Missing pairs force the two projections at 287–320. Conversely both projections cover the patch at 341. Both directions enter Coverage at 348. |
| #221 367–369, #263 217–219, 242–257 | 538–558 | The bound on protected pairs and the two box laws put the fresh column in the union. Old coverage and freshness rule out either exclusive column. |
| #263 283–412, 415–470, 584–597, 636–698 | 220–349, 352–407, 410–492 | Coverage and Safety enter at 424 and 427. The upper bound and both projection tests yield Law at 491. FitsRowsDef expresses the lower inclusion by membership. |
| #263 158–168, 701–744 | 516–534, 645–675, 752–794 | Apply Law at 652 and 670 for $Y$, then at 760 and 777 for $Z$. The new upper bound comes from Update at 700. TestColumn is used at 765 and 783. |

## Comparison

The sole locked offline comparison on processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` exited 0 with JSON success and
empty stderr. All seven input hashes were unchanged. The six common
files match Base `966bd357269e7e20ad62211fa444f634ef034749`. Article
SHA-256 is `e2939102f48402d78078f739b254c943fc700ca22763b081c252aa5c6c39864c`.
Static counting found 179 justifications with at most six atoms each.
The native output gives no runtime atom counts. Formal admission remains open.
