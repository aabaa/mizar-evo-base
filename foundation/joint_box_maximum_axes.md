# Enlarging a minimum joint completion

[JointBoxMaximumAxes](src/joint_box_maximum_axes.miz#L184-L195) is an original
Base result for [N12M09](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8303240479).
Its [maximum_axes conclusion](src/joint_box_maximum_axes.miz#L161-L182)
gives both intervals of permitted axes, their greatest elements and the
test for using both greatest elements together.

Let $R=I\times J$ and $S=K\times L$ have nonempty axes. Use actual points
in both gaps

$$
(a,b)\in(I\setminus K)\times(L\setminus J),\qquad
(c,d)\in(K\setminus I)\times(J\setminus L).
$$

Fix $B\subseteq R\cup S$. Each of $D=X\times Y$ and $E=P\times Q$
avoids $B$ and alone completes $R,S$ to cover
$(I\cup K)\times(J\cup L)$. A joint completion also contains $D$ and $E$.

## Minimum and permitted axes

Write $U=X\cup P$ and $V=Y\cup Q$. Every enclosing box contains
$M=U\times V$. This is the **least joint completion** exactly when
$B$ misses both $X\times Q$ and $P\times Y$. A hit in either product
rules out every joint completion.

Assume both products are clear. Define

$$
G=\{x\in I\cup K : (\{x\}\times V)\cap B=\varnothing\},\qquad
H=\{y\in J\cup L : (U\times\{y\})\cap B=\varnothing\}.
$$

| Fixed axis | All bounded joint completions | Greatest variable axis | Required bound for attainment |
| --- | --- | --- | --- |
| Columns $V$ | $A\times V$ with $U\subseteq A\subseteq G$ | $G$ | $U\subseteq I\cup K$ |
| Rows $U$ | $U\times C$ with $V\subseteq C\subseteq H$ | $H$ | $V\subseteq J\cup L$ |

Only the variable axis is bounded in each row, following #263.
If its required minimum falls outside the bound the interval is empty.
The minimum result itself allows outside coordinates. Without a bound
on the variable axis, fresh outside coordinates are harmless because
$B\subseteq R\cup S$.

## When both maxima work

Assume both bounds. **Every protected point must share its row with
a protected point in columns $V$, or share its column with a protected
point in rows $U$.** The point itself can serve as the witness. Equivalently,

$$
\forall (x,y)\in B,\qquad
(\exists v\in V\ (x,v)\in B)\quad\lor\quad
(\exists u\in U\ (u,y)\in B).
$$

This is [compatible_axes](src/joint_box_maximum_axes.miz#L140-L159),
expressed by negating the two availability tests. On $B$ the ambient
bounds hold automatically. Thus a violation selects exactly a point
of $B\cap(G\times H)$. The same point belongs to
$(G\setminus U)\times(H\setminus V)$ because $G\times V$ and
$U\times H$ are safe. Conversely any such protected point blocks
simultaneous attainment. [Together](src/joint_box_maximum_axes.miz#L985-L1173)
proves both directions and takes the offending coordinates at line 1071.

For example, let $I=\{a,r\}$, $K=\{c,r\}$, $J=\{d,s\}$,
$L=\{b,s\}$ with distinct labels. Take both inputs equal to
$\{a,c\}\times\{b,d\}$ and protect only $(r,s)$. The minimum works.
Row $r$ and column $s$ can each be added alone, but adding both includes
the protected point. Protecting $(r,b)$ as well excludes $r$ from $G$,
and the two new maxima work together.

## Use of the parent proofs

The six common inputs leave one article slot. The proof retains the
parent predicates and rederives the implications locally. Sets, unions
and products are supplied by their membership laws. Box containment,
coverage and protection are tested on ordered pairs. No comprehension
or equality on other elements is required.

* [#280 at bc9f3f0](https://github.com/aabaa/mizar-evo-base/blob/bc9f3f0088f148ca6c39046f2c8663e59ad25165/foundation/src/protected_box_joint_extension.miz#L172-L188)
  supplies the hypotheses at 173–178 and the union, enclosure, containment,
  joint and cross tests at 118–141 and 150–155. These appear locally at
  185–190 and 107–138. Lines 199–215 and 256–271 yield
  [Missing and Anchors](src/joint_box_maximum_axes.miz#L206-L250).
  The containment argument at 793–855 now pairs coordinates with the
  gap witnesses $(a,b)$ in $D$ and $(c,d)$ in $E$. Its
  [Projection](src/joint_box_maximum_axes.miz#L584-L677) enters Least
  at 687 and Shape at 742. Lines 627–682, 740–763 and 858–892 supply
  the enclosure, coverage transfer, cross test and downward avoidance
  arguments at 521–583, 694–728 and 769–796.
* [Shape](src/joint_box_maximum_axes.miz#L730-L802) characterizes joint
  success by the two union-axis inclusions and avoidance. Minimum uses
  it at 867 with both original exclusions and both cross exclusions.
  The resulting avoidance of $M$ at 879–883 is used to fit the minimum
  axes inside the maxima. Shape also supplies the lower bounds at 901
  and 951 and reduces simultaneous success to avoidance at 1126–1128.
* [#263 at bbcc78d](https://github.com/aabaa/mizar-evo-base/blob/bbcc78d9b9a6c2b08f683ae79c9ccae855b87aa3/foundation/src/fixed_axis_protected_box.miz#L575-L745)
  supplies the availability, safety, bound and allowed-row predicates at
  97–108 and 116–126, retained at 55–78. Safety at 415–470 is rederived
  with variable columns at 253–308. Its use at 379 gives the two
  directions of Upper from 638–694 at 380–436. Lines 310–365 and
  439–508 derive the column version with the same ordered pairs.
  [FixedColumns and FixedRows](src/joint_box_maximum_axes.miz#L885-L983)
  apply these upper tests at 906, 915, 956 and 965. The endpoint step
  from 722–743 uses the new intervals at 925 and 975. The lower bounds
  here must retain both boxes, so the symmetric differences alone would
  be insufficient. Both upper tests enter Together at 996 and 999.

## Initial comparison

The single locked offline comparison with
`b909a5faba5cb31877c17e0d6f6359db3972eb55` exited 0 with JSON success
and empty stderr. The seven frozen files were unchanged. The six common
files matched Base `966bd357269e7e20ad62211fa444f634ef034749`.
Article SHA-256 was
`f167c795f3e9d2bbdad7390f241da72201ea3fd173965a4c07a8921979b0c3ed`.
Static accounting covered 302 reachable justifications, maximum six
atoms. The processor supplies no runtime count. Formal admission remains open.
