# When two protected completions fit in one box

[ProtectedBoxJointExtension](src/protected_box_joint_extension.miz#L172-L188)
is an original Base result for N10M07.

Let $R=I\times J$ and $S=K\times L$ have nonempty axes. As in Base
[#221](https://github.com/aabaa/mizar-evo-base/pull/221) and
[#263](https://github.com/aabaa/mizar-evo-base/pull/263), require actual
witnesses in both missing regions

$$
(a,b)\in(I\setminus K)\times(L\setminus J),\qquad
(c,d)\in(K\setminus I)\times(J\setminus L).
$$

Fix one $B\subseteq R\cup S$. An allowable completion avoids $B$ and,
together with $R$ and $S$, covers $(I\cup K)\times(J\cup L)$.
Supply two such completions $D=X\times Y$ and $E=P\times Q$.
Here $(X,Y)=(X_1,Y_1)$ and $(P,Q)=(X_2,Y_2)$.

**An allowable box containing both exists exactly when**

$$
B\cap(X\times Q)=\varnothing
\quad\text{and}\quad
B\cap(P\times Y)=\varnothing.
$$

When possible, the **least** joint extension is

$$
M=U\times V,\qquad U=X\cup P,\qquad V=Y\cup Q.
$$

Every rectangle containing both inputs contains $M$, even if that
rectangle hits $B$. The two inputs already avoid $B$, so only the two
cross products can introduce a hit.

## Why separate safety can fail

Take $I=\{a,r\}$, $K=\{c,r\}$, $J=\{d,s\}$, $L=\{b,s\}$ and
$B=\{(r,s)\}$, with distinct labels. The missing points are $(a,b)$
and $(c,d)$. The two boxes

$$
D=\{a,c,r\}\times\{b,d\},\qquad
E=\{a,c\}\times\{b,d,s\}
$$

each cover both points. The first omits column $s$ and the second
omits row $r$. Every containing rectangle must include $(r,s)$ in
$X\times Q$. Swapping the inputs exhibits the opposite obstruction.

In general, [ConflictDef and HitDef](src/protected_box_joint_extension.miz#L157-L170)
give a witness $(x,y)\in B$ lying in

$$
((X\setminus P)\times(Q\setminus Y))\ \cup\
((P\setminus X)\times(Y\setminus Q)).
$$

It also lies in $(I\cap K)\times(J\cap L)$. Indeed, both completions
must use every exclusive row and column of the originals. A coordinate
selected by only one completion cannot be exclusive in the originals,
and the bound on $B$ places both coordinates in the original unions.
[Obstruction](src/protected_box_joint_extension.miz#L504-L618) takes
the offending coordinates at line 573 and proves the converse for
every witness. This equivalence needs no supplied union product.

## Scope and proof dependencies

The article tests boxes, containment, coverage and avoidance on ordered
pairs. The union axes and their product are supplied by membership laws.
As in #221, the existential equivalence is given by necessity for every
candidate and explicit witnesses for sufficiency. No set construction
or equality on non-pair elements is assumed.

Six common files leave one article slot. The article retains the
original definitions and rederives the following implications locally.

* [#263, lines 149–159 and 269–384](https://github.com/aabaa/mizar-evo-base/blob/bbcc78d9b9a6c2b08f683ae79c9ccae855b87aa3/foundation/src/fixed_axis_protected_box.miz#L149-L159)
  supplies the coverage projection. [Coverage](src/protected_box_joint_extension.miz#L231-L326)
  uses $b,d$ to force rows and $a,c$ to force columns. The resulting
  inclusions enter both the corner proof and the shared-coordinate
  argument at lines 514–571.
* [#221, lines 250–273](https://github.com/aabaa/mizar-evo-base/blob/dc00baf6e4c873bfbb4a916e3df72d43fb65cdf5/foundation/src/protected_box_overlap.miz#L250-L273)
  forces the two original corners via the symmetric difference product.
  [Traces](src/protected_box_joint_extension.miz#L218-L228) and
  [Anchors](src/protected_box_joint_extension.miz#L386-L444) recover this
  argument. [Least](src/protected_box_joint_extension.miz#L764-L892)
  uses $(a,d)\in D$ and $(c,b)\in E$ to pair each selected coordinate
  with a partner in its own box. This derives both axis inclusions from
  pair containment. Transfer then forces all of $M$ into any containing
  box. Avoidance descends to $M$, so both crosses must be clear.
* [#263, lines 415–470](https://github.com/aabaa/mizar-evo-base/blob/bbcc78d9b9a6c2b08f683ae79c9ccae855b87aa3/foundation/src/fixed_axis_protected_box.miz#L415-L470)
  identifies avoidance with availability of every selected row at fixed
  columns. [Safety](src/protected_box_joint_extension.miz#L329-L384)
  is used forward at $Y,Q$ in [Original](src/protected_box_joint_extension.miz#L456-L500)
  and backward at $V$ in [Build](src/protected_box_joint_extension.miz#L621-L723).
  The two diagonal exclusions and the two cross exclusions together
  prove row availability at $V$. Coverage follows from containment of $D$.
* [Criterion](src/protected_box_joint_extension.miz#L725-L918) proves
  the equivalence for $M$, takes $U,V,M$ at line 910 and derives the
  witness on failure. The unrestricted result allows outside coordinates.
  [Bounded](src/protected_box_joint_extension.miz#L921-L955) also proves
  #263's solution predicate when both input row sets lie in $I\cup K$.

N6M13 concerns uniqueness of two additions that are disjoint from the
originals and cover the gaps jointly. Here each input covers both gaps
alone and only the common protected region must be avoided. The earlier
STOP remains closed.

## Local comparison

One locked, offline comparison on processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` exited 0 with JSON success
and empty stderr. All seven frozen inputs were unchanged. The six
common files match Base `966bd357269e7e20ad62211fa444f634ef034749`.
The article SHA-256 is
`f3db888fc33f3c9559f578d7bef8d8aaa4f6f3da3df16b9a3c52eb9041a74dee`.
Static accounting covered 245 reachable justifications, maximum six
atoms. The verifier reports no runtime atom counts. Formal admission
remains open.
