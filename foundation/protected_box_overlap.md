# Least overlap of a rectangular completion

[ProtectedBoxOverlap](src/protected_box_overlap.miz#L103-L119) is an original Base
result for [Formal #39, item N4M06](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8291936260).
All laws, inclusions and disjointness tests concern ordered pairs.

Let $R=I\times J$ and $S=K\times L$ have nonempty axes. Assume actual witnesses

$$
(a,b)\in (I\setminus K)\times(L\setminus J),\qquad
(c,d)\in (K\setminus I)\times(J\setminus L).
$$

A completion is one box $D=X\times Y$ such that $R\cup S\cup D$ covers
$(I\cup K)\times(J\cup L)$. The two originals may overlap, and $D$ may
extend beyond those axes. Every completion satisfies

$$
C_R=(I\setminus K)\times(J\setminus L)\subseteq R\cap D,\qquad
C_S=(K\setminus I)\times(L\setminus J)\subseteq S\cap D.
$$

**Both bounds are attained together.** Supply $U=I\triangle K$,
$V=J\triangle L$ and $M=U\times V$ by their membership laws. Then $M$
completes the boxes with $R\cap M=C_R$ and $S\cap M=C_S$. In particular
every original pair outside the indicated parts can be spared simultaneously.

## Protecting a supplied region

For any $B\subseteq R\cup S$ and the supplied product above,

$$
\begin{aligned}
&\text{some completion avoids }B \\
&\quad\Longleftrightarrow\quad B\cap C_R=\varnothing\ \land\ B\cap C_S=\varnothing \\
&\quad\Longleftrightarrow\quad M\cap B=\varnothing .
\end{aligned}
$$

The theorem gives the existential equivalence in two directions.

* [Necessity](src/protected_box_overlap.miz#L262-L296) quantifies over
  **every** covering $X,Y,D$. Any $B$ avoided by that $D$ misses both
  parts. This direction uses neither the bound on $B$ nor a supplied $M$.
* [Sufficiency](src/protected_box_overlap.miz#L361-L431) uses the bound at
  lines 367–379. Each protected pair lies in an original, so it lies in
  $M$ exactly when it belongs to one of the two parts. Lines 381–416
  prove the equivalence for $M$. Lines 417–428 give $U,V,M$ as the
  three witnesses of [can_avoid](src/protected_box_overlap.miz#L97-L101).

The bound matters. A protected missing pair would miss both parts but
would have to be covered. No assertion is made for an empty gap. No
existence of difference sets or product sets is inferred from their tests.

## Use of prior conditions

The six unchanged Base files leave one article slot. The proof retains
the definitions below and derives the needed implications locally.
The source references are
[#196 MinimalBoxFill](https://github.com/aabaa/mizar-evo-base/blob/ef8f5e0554dd4c151ef75d5774c2ce324940e632/foundation/src/minimal_box_fill.miz#L91-L102)
and [#206 SingleRectangularPatch](https://github.com/aabaa/mizar-evo-base/blob/c72a2b686e1b526a17c280a7d691dcb3327614d8/foundation/src/single_rectangular_patch.miz#L88-L98).

| Prior lines | Local lines | Role |
| --- | --- | --- |
| #196 and #206 6–9, 12–16 | [6–16](src/protected_box_overlap.miz#L6-L16) | Exact HasPointDef and BoxDef. Line 104 retains nonemptiness, already implied by the gap witnesses. Lines 129, 131, 182 and 315 unfold the four box laws. |
| #196 61–66, 69–74, 76–81, 84–89 and #206 18–46 | [18–46](src/protected_box_overlap.miz#L18-L46) | Exact AxesDef, GapDef, ContainsGapsDef and CoversDef. The gap tests at 106 and 126 yield the four exclusive coordinates at 160–171. |
| #196 112–126, 256–305 and #206 113–123, 178–221 | [134–144](src/protected_box_overlap.miz#L134-L144), [184–208](src/protected_box_overlap.miz#L184-L208), [328–347](src/protected_box_overlap.miz#L328-L347) | Missing characterizes the pairs left over. Lines 191–208 force both gaps into $D$. Lines 337–346 use the reverse implication for $M$. |
| #206 48–53, 62–67 | [48–61](src/protected_box_overlap.miz#L48-L61) | Exact DeltaDef and PatchDef. Traces at 147–157 intersects the pair test with each box law. Lines 310–326 identify the supplied $M$ with that test. |
| #206 143–154, 223–291 | [160–171](src/protected_box_overlap.miz#L160-L171), [210–260](src/protected_box_overlap.miz#L210-L260) | Rows uses $(x,b)$ or $(x,d)$ at 215–227. Columns uses $(a,y)$ or $(c,y)$ at 235–247. Every combines these projections with rectangularity at 259. |

[Forced](src/protected_box_overlap.miz#L262-L273) uses Every and Traces
for arbitrary pairs in the two parts. [Tight](src/protected_box_overlap.miz#L348-L359)
uses the same trace identities in both directions. The two particular
hits $(a,d)$ and $(c,b)$ of #206 alone would give no criterion for
protecting other pairs.

## Native comparison

The sole locked, offline comparison on processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` exited 0 with JSON success
and empty stderr. All seven input hashes were unchanged. The workspace
manifest and lockfile, Foundation manifest, lib.rs, relations.miz and
subset.miz matched Base `966bd357269e7e20ad62211fa444f634ef034749`.
The article SHA-256 was
`cb0ffb82f8ef673730ca706cac10e26c3ec813b97135ed05e347b6b9a01b2c0c`.
Static accounting found 85 justifications with at most six atoms each.
The processor reports no runtime atom counts. Formal admission remains open.
