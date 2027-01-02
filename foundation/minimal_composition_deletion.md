# N8M13 · Repair at one terminal and survival at another

[MinimalCompositionDeletion](src/minimal_composition_deletion.miz#L61)
is an original Base result for [owner item 13](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8297375190).
Follow $R\subseteq A\times B$ first, then $S,T\subseteq B\times C$.
Fix a lost pair $(x,z)$ in $(S\setminus T)\circ R$ but outside
$(S\circ R)\setminus(T\circ R)$. Write $X=\{b\in B:(x,b)\in R\}$ and set

$$
L_v=\{b\in X:(b,v)\in S\setminus T\},\qquad
M_z=\{b\in X:(b,z)\in T\}.
$$

**A repair at $z$ can keep an exclusive path to $w$ exactly when
$L_w\not\subseteq M_z$.** In that case the least repair keeps every
path through $L_w\setminus M_z$. When $L_w\subseteq M_z$, all repairs
destroy every original exclusive path to $w$. The test concerns survival
of a witness at $w$. It makes no assertion about equality of the two
compositions there.

## Which edges must go?

[The deletion](src/minimal_composition_deletion.miz#L18) uses indices
$D\subseteq X$ and forms $R_D=R\setminus(\{x\}\times D)$. Each index
names exactly one existing edge, so inclusion of indices is inclusion
of deleted edges. Other rows stay fixed. Both compositions use $R_D$.

* [Lines 134–200](src/minimal_composition_deletion.miz#L134) show that for
  any second relation $U$ and terminal $v$, a path disappears entirely
  precisely when $D$ contains every original intermediate for $U,v$.
  An uncovered intermediate still has its first edge and the same last edge.
* [Lines 202–228](src/minimal_composition_deletion.miz#L202) require an
  exclusive witness after deletion. That witness already supplies an
  $S$ path. Equality at $(x,z)$ then requires exactly the absence of
  a $T$ path. Thus $D$ repairs the pair iff
  $M_z\subseteq D\subseteq X$ and $L_z\not\subseteq D$.
  Deleting all exclusive paths cannot qualify even if equality holds.
* [Lines 230–353](src/minimal_composition_deletion.miz#L230) use
  $L_z\ne\varnothing$ and $L_z\cap M_z=\varnothing$ to show $M_z$
  itself works. Every repair contains it. Any other least repair is
  contained in it too, so extensionality gives equality.

## Using the same deletion at w

[Lines 355–412](src/minimal_composition_deletion.miz#L355) specialize
the path test to $S\setminus T,w$. For a particular repair $D$ the
test for total loss is $L_w\subseteq D$. Substituting $M_z$ gives the
least-repair test. Inclusion transfers loss to every larger repair.
If $L_w$ was empty the inclusion is vacuous. For loss of a previously
available path family, require $L_w\ne\varnothing$ as well.

For example, take $X=\{a,b,c\}$, $L_z=\{a\}$ and $M_z=\{b\}$.
If $L_w=\{b\}$, no repair can save a witness at $w$. If instead
$L_w=\{b,c\}$, deleting only $(x,b)$ saves the path through $c$.
Deleting both $(x,b)$ and $(x,c)$ still repairs $z$ but loses that path.

## Exact dependency and scope

The isolated root reproduces [Base #231 lines 2–16](https://github.com/aabaa/mizar-evo-base/blob/176e9539608d4552011f6b23f444f83cd5066dc6/foundation/src/composition_difference_obstruction.miz#L2-L16)
including the two leaf imports, bounded path and set difference.
Its [hypothesis](src/minimal_composition_deletion.miz#L62) uses the
[loss side of #231 lines 49–55](https://github.com/aabaa/mizar-evo-base/blob/176e9539608d4552011f6b23f444f83cd5066dc6/foundation/src/composition_difference_obstruction.miz#L49-L55)
under the same three product bounds. [Join and Project](src/minimal_composition_deletion.miz#L85)
rederive [#231 lines 65–77](https://github.com/aabaa/mizar-evo-base/blob/176e9539608d4552011f6b23f444f83cd5066dc6/foundation/src/composition_difference_obstruction.miz#L65-L77)
and the [positive projection at 129–152](https://github.com/aabaa/mizar-evo-base/blob/176e9539608d4552011f6b23f444f83cd5066dc6/foundation/src/composition_difference_obstruction.miz#L129-L152)
for an arbitrary first relation. Lines 125–132 apply the projection to
$R$ to recover the competing $T$ path, so $M_z$ is nonempty. Lines
207–216 apply it to $R_D$. A competing $T$ edge may also belong to $S$.

#231 identifies a two-intermediate obstruction in the original relations.
N6M02 asked for maximal allowed intermediate domains and allowed either
witness family to vanish. It remains STOP / NO-RETEST and supplies no
lemma. Here $B,S,T$ stay fixed, an exclusive witness at $z$ must survive,
and the effect on a second terminal determines compatibility.

## Comparison record

The sole locked, offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with fixed processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` exited 0 with JSON success
and empty stderr. The seven inputs were unchanged. The root SHA-256 was
`46cae798acc7f67428818bfd8dac06032b65ee3c33bba0d71bc679e084d7d561`.
Static review covered 60 justifications with a six-atom maximum.
The processor emitted no per-step trace. Enumeration of 266,305 relation
triples and 222,208 candidate cuts at 40,192 lost pairs is supplementary
only. Formal admission remains on hold.
