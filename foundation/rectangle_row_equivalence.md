# B76 · The rectangle law and overlapping rows

Original Base draft for [Formal #39, B76](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8246704544).
[Public theorem and proof](src/rectangle_row_equivalence.miz#L56)

Let $R\subseteq A\times B$. Write $R_x=\{y\in B:xRy\}$ for the
bounded test at a single source. Then

$$
\bigl(\forall x,y,z,w\quad xRy\land zRy\land zRw\Rightarrow xRw\bigr)
\iff
\bigl(\forall x,z\in A\quad R_x=R_z\ \lor\ R_x\cap R_z=\varnothing\bigr).
$$

When the law holds, the inverse satisfies it too, and sharing a column
defines an equivalence relation on $\operatorname{dom}R$.

## Why the criterion works

[Suppose two rows share a column](src/rectangle_row_equivalence.miz#L120)
$y$. For any $w\in R_z$, the three edges $xRy,zRy,zRw$ give $xRw$.
Interchanging $x$ and $z$ gives the other inclusion. If there is no
shared column the rows are disjoint. The alternatives are inclusive
because two empty rows are both equal and disjoint.

[Conversely](src/rectangle_row_equivalence.miz#L175), the product bound
places $x,z$ in $A$ and $y,w$ in $B$. The first two edges witness
overlap at $y$, so the row criterion forces equality. The third edge
then gives the missing one.

[Inverse inheritance](src/rectangle_row_equivalence.miz#L237) is stated
for every $I$ satisfying $aRb\iff bIa$. Given $xIy,zIy,zIw$, read the
edges in reverse order to obtain $wRz,yRz,yRx$. Completion gives $wRx$,
hence $xIw$. This proves the law for the converse using only its edge
description.

## The exact carrier

[Two bounded cuts](src/rectangle_row_equivalence.miz#L35) provide explicit
witnesses for every relation, including the empty one.

$$
D=\{x\in A:\exists y\in B\;xRy\},\qquad
E=\{(x,z)\in D\times D:\exists y\in B\;(xRy\land zRy)\}.
$$

The bound on $R$ gives $D=\operatorname{dom}R$. The square bound on $E$
excludes nonpairs. [Decoding a pair](src/rectangle_row_equivalence.miz#L368)
uses ordered-pair injectivity. Every $x\in D$ has a column witnessing
$xEx$, and the same witness works with endpoints exchanged. These
two properties hold without the rectangle law. For
[transitivity](src/rectangle_row_equivalence.miz#L288), if $xEz$ and
$zEt$, the law gives $R_x=R_z$. A column shared by $z,t$ therefore
also witnesses $xEt$. No row family, quotient or partition is needed.

For example, rows $\{0\},\{0,1\},\{1\}$ give an overlap path whose
endpoints are disjoint. The first two rows violate the rectangle law.
With rows $\{0,1\},\{0,1\},\varnothing,\varnothing$ the law holds.
Only the first two sources occur in $E$.

## Scope and evidence

The screen reconciled 312 prior comparisons across 69 series. B74
compares rows on all of $A$ after complementary column restrictions.
B27 STOP studied converse composites and diagonal inclusions. This
proof works directly on the occupied square. No earlier proof was
submitted. All STOP decisions and the existing HOLD remain in force.

| Local comparison 001 | Saved value |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement SHA-256 | `99389664ff44c508a571121a700c97d629a0ff3c28b5e629c2d0e3749656ee4b` |
| Module SHA-256 | `79124b8952d2578e66f8f91556ca5246b7018b69d5cf9dba08d0a27c42f3063c` |
| Locked offline metadata and verification | Both exited 0. Verification returned `success=true` with empty stderr. |

All seven inputs were unchanged. The fixed six-atom limit was preserved.
Separate finite checks covered all 74,963 graphs for carrier sizes zero
through four. Of the 3,499 rectangular graphs, 2,200 had an empty row
and 2,220 had a multivalued row. The counts can overlap.

Local draft only. Independent review is pending. No solver, full run,
proof replay, formal acceptance, pin, signature, Kernel or TCB change.
