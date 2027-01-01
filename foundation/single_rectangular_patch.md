# One rectangular patch for two boxes

[SingleRectangularPatch](src/single_rectangular_patch.miz#L88-L98) is an
original Base result for [Formal #39, N3M03](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8290531160).
Let the four original axes be nonempty. For supplied boxes
$R=I\times J$ and $S=K\times L$, take actual points

$$
(a,b)\in P=(I\setminus K)\times(L\setminus J),
\qquad (c,d)\in Q=(K\setminus I)\times(J\setminus L).
$$

For every supplied box $D=X\times Y$,

$$
(I\cup K)\times(J\cup L)\subseteq R\cup S\cup D
\quad\Longleftrightarrow\quad
I\mathbin{\triangle}K\subseteq X
\quad\text{and}\quad J\mathbin{\triangle}L\subseteq Y.
$$

Thus the least rectangular patch is
$M=(I\mathbin{\triangle}K)\times(J\mathbin{\triangle}L)$.
It meets $R$ at $(a,d)$ and $S$ at $(c,b)$. Since every covering box
contains $M$, **no single covering box can be disjoint from either
original**. The originals may overlap and $D$ may extend beyond the target.
All formulas describe membership at ordered pairs. The article uses the
[pair test for $M$](src/single_rectangular_patch.miz#L48-L73) without
assuming that any new set exists.

## Where the two witnesses enter

By the pointwise equivalence from #196, $D$ must supply every pair in
$P$ and $Q$. To force an arbitrary coordinate of the patch, pair it with
the opposite coordinate of the appropriate witness.

| Coordinate | Pair forced into $D$ | Consequence |
| --- | --- | --- |
| $x\in I\setminus K$ | $(x,b)\in P$ | $x\in X$ |
| $x\in K\setminus I$ | $(x,d)\in Q$ | $x\in X$ |
| $y\in J\setminus L$ | $(c,y)\in Q$ | $y\in Y$ |
| $y\in L\setminus J$ | $(a,y)\in P$ | $y\in Y$ |

[Rows and Columns](src/single_rectangular_patch.miz#L223-L271) apply
the box law for $D$ to these pairs. Nonemptiness of the axes alone
would supply no such exclusive partners. The theorem requires both gap
witnesses throughout and makes no claim when either gap is empty.

Conversely, [Embed and Fill](src/single_rectangular_patch.miz#L273-L311)
show that the two inclusions put all of $M$ in $D$, hence both missing
regions. [Completion](src/single_rectangular_patch.miz#L124-L140)
also shows directly that $M$ suffices. The crossed witnesses give
[HitR and HitS](src/single_rectangular_patch.miz#L142-L166).
[Forced](src/single_rectangular_patch.miz#L313-L338) transports both
hits through $M\subseteq D$ and supplies the two intersection witnesses
at lines 326 and 333.

## Dependency on the saved #196 article

The fixed seven inputs leave one article slot after the six Base files.
The proof rederives the needed clauses of
[MinimalBoxFill at ef8f5e0](https://github.com/aabaa/mizar-evo-base/blob/ef8f5e0554dd4c151ef75d5774c2ce324940e632/foundation/src/minimal_box_fill.miz#L91-L102).
That theorem characterizes arbitrary additions by containment of $P$ and
$Q$. The new step projects these requirements onto both axes of a single
box and proves the unavoidable intersections.

| #196 source lines | Local lines | Use |
| --- | --- | --- |
| 6–9, 12–16 | [6–16](src/single_rectangular_patch.miz#L6-L16) | Exact HasPointDef and BoxDef. Line 89 retains nonemptiness. Lines 108, 110 and 176 unfold all three box laws. |
| 61–66, 69–74 | [18–31](src/single_rectangular_patch.miz#L18-L31) | Exact AxesDef and GapDef. Line 122 derives Missing. Lines 144–154 extract the exclusive coordinates used at 159, 165, 237 and 257. |
| 76–81, 84–89 | [33–46](src/single_rectangular_patch.miz#L33-L46) | Exact ContainsGapsDef and CoversDef. Lines 186, 199, 206 and 218 convert between predicates and pair tests. Lines 229 and 308 connect Project and Fill to the same gap predicate. |
| 112–113, 118–126 | [107–139](src/single_rectangular_patch.miz#L107-L139) | Missing derives the middle equivalence of Split from both box laws. Its instances at 136, 196 and 215 drive completion and both directions of Residual. |
| 102, 256–305 | [178–221](src/single_rectangular_patch.miz#L178-L221) | Residual derives the #196 coverage equivalence for this $D$. Line 311 uses it with Project, Embed and Fill. Line 319 uses the resulting criterion for minimality. |

## Native comparison

The sole locked, offline comparison on processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` exited 0 with JSON success
and empty stderr. Seven input hashes stayed unchanged. The workspace
manifest and lockfile, Foundation manifest, lib.rs, relations.miz and
subset.miz matched Base `966bd357269e7e20ad62211fa444f634ef034749`.
The article SHA-256 was
`a7fac015199acc8c8df23d4aeaaba2d50cc75ca11ab6216f5219b2a541dab0ac`.
Static accounting found 69 justifications with at most six atoms.
The native output reports no atom count. Formal admission remains open.
