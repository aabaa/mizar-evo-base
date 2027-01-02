# Completing two boxes with the columns fixed

[FixedAxisProtectedBox](src/fixed_axis_protected_box.miz#L149-L168) is an
original Base result for [Formal #39, N8M12](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8297375190).
Let $R=I\times J$ and $S=K\times L$ have nonempty axes. Require actual
points in **both** missing regions

$$
(a,b)\in(I\setminus K)\times(L\setminus J),\qquad
(c,d)\in(K\setminus I)\times(J\setminus L).
$$

Fix $Y$ and $B\subseteq R\cup S$. A single box $D=X\times Y$ must avoid
$B$ and, together with $R,S$, cover $(I\cup K)\times(J\cup L)$. Write

$$
U=I\triangle K,\quad V=J\triangle L,\quad
P_Y=\{x:\exists y\in Y,\ (x,y)\in B\},\quad
G=(I\cup K)\setminus P_Y.
$$

**Feasibility is equivalent to $V\subseteq Y$ and $U\cap P_Y=\varnothing$.**
When feasible, the solutions within the row union are exactly
$U\subseteq X\subseteq G$. The least is $U$, the greatest is $G$, and
each row of $G\setminus U$ can be chosen independently. Columns outside
$J\cup L$ are harmless. Rows outside $I\cup K$ are allowed in the
necessity argument and excluded from the maximum claim.

## Why fixing the columns matters

With both axes free, #221 permits every protected region missing the
two corners $(I\setminus K)\times(J\setminus L)$ and
$(K\setminus I)\times(L\setminus J)$. When $V\subseteq Y$,
[Split](src/fixed_axis_protected_box.miz#L232-L266) proves that on $B$
the least fixed box hits exactly these corners plus
$U\times(Y\cap J\cap L)$. The bound on $B$ puts its columns in $J\cup L$.

For example, take $I=\{1\}$, $K=\{2\}$, $J=\{p,s\}$ and $L=\{q,s\}$.
The gaps contain $(1,q)$ and $(2,p)$. Protect $(1,s)$. Choosing
$Y=\{p,q\}$ works. Fixing $Y=\{p,q,s\}$ forces a hit on row 1 even
though both corners are clear.

## Proof and supply conditions

All statements about boxes and protected points use ordered-pair
membership. As in the parent articles, sets and products are supplied
by their membership laws. The proof constructs no sets by comprehension.
[AvailableDef through FeasibleDef](src/fixed_axis_protected_box.miz#L96-L139)
test $x\notin P_Y$ directly, so $P_Y$ itself need not be supplied.

* [Coverage](src/fixed_axis_protected_box.miz#L283-L412) forces every
  exclusive row via $(x,b)$ or $(x,d)$ and every exclusive column via
  $(a,y)$ or $(c,y)$. Conversely both inclusions fill every missing pair.
  No empty-gap claim is made.
* [Safety and Necessary](src/fixed_axis_protected_box.miz#L414-L502)
  turn avoidance into availability of every selected row. This gives
  the necessary implication for every covering, avoiding box.
* [Minimum](src/fixed_axis_protected_box.miz#L504-L573) takes the supplied
  $U$ and $M=U\times Y$ as the two witnesses at line 569. This proves
  the sufficient implication without requiring $G$ or its product.
  The columns remain fixed outside the existential quantifier.
* [Interval](src/fixed_axis_protected_box.miz#L575-L747) uses the exact
  membership law for $G$. Lower and Upper independently convert the row
  requirement and bounded avoidance to inclusions. Line 698 proves for
  every supplied $X,D=X\times Y$ that bounded success is equivalent to
  $V\subseteq Y$ and $U\subseteq X\subseteq G$. Ordered gives
  $U\subseteq G$ under the protection test. Maximum applies the same
  law to the supplied $N=G\times Y$.

## Use of the saved Base proofs

The six common inputs leave one article slot. The proof retains the
following definitions and derives the needed implications locally.
Line numbers refer to the exact saved
[#206 SingleRectangularPatch](https://github.com/aabaa/mizar-evo-base/blob/c72a2b686e1b526a17c280a7d691dcb3327614d8/foundation/src/single_rectangular_patch.miz#L88-L98)
and [#221 ProtectedBoxOverlap](https://github.com/aabaa/mizar-evo-base/blob/dc00baf6e4c873bfbb4a916e3df72d43fb65cdf5/foundation/src/protected_box_overlap.miz#L103-L119).

| Saved lines | Local lines | Use |
| --- | --- | --- |
| #206 6–67, #221 6–53 and 56–61 | 6–67 | Exact HasPointDef, BoxDef, AxesDef, GapDef, ContainsGapsDef, CoversDef, DeltaDef, IncludesDeltaDef and PatchDef. |
| #206 89–91, 107–129, 143–154, #221 104–106, 128–144, 160–171 | 150–152, 179–201, 269–280 | Same box laws and two actual witnesses. Missing enters both directions at 309 and 328. Inside enters at 406. |
| #206 174–271, 273–311 | 287–384, 386–411 | Residual and Project give necessity at 350–383. Supply combines the needed parts of Embed and Fill at 404–409. Coverage is used at 480, 543 and 594. |
| #221 63–89, 146–157, 367–379 | 69–95, 203–229, 232–265 | Exact CornerDef, DeltaAxisDef, ProtectedDef and AvoidsDef. Traces and the bound on B give Within directly with the patch test. Lines 253–265 use it to separate the shared columns. |
| #221 310–311, 383–397, 405–415 | 426–469, 515–517 | Retain the row law and both directions of the pairwise avoidance test. The box law now uses all of Y. Safety is used at 487, 560 and 597. |

## Comparison record

One locked, offline comparison on processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` exited 0 with JSON success and
empty stderr. Seven input hashes were unchanged. Cargo.toml, Cargo.lock,
foundation/Cargo.toml, lib.rs, relations.miz and subset.miz matched Base
`966bd357269e7e20ad62211fa444f634ef034749`. Article SHA-256 was
`33d6983803c39cf729e9915c6da42ab6fd8b09e3576eb240b31cb807231296c1`.
Static accounting found 166 justifications with at most six atoms each.
Native output contains no runtime atom counts. Formal admission remains open.
