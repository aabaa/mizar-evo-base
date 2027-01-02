# N11M11 · Protecting every path while repairing composition difference

[ProtectedCompositionPaths](src/protected_composition_paths.miz#L114) is an original Base result.
Fix $R\subseteq A\times B$ and $S,T\subseteq B\times C$. Follow $R$ first.
Suppose $(x,z)$ belongs to $(S\setminus T)\circ R$ but falls outside
$(S\circ R)\setminus(T\circ R)$. Write

$$
X=\{y\in B:(x,y)\in R\},\qquad
L_w=\{y\in X:(y,w)\in S\setminus T\},\qquad
M_z=\{y\in X:(y,z)\in T\}.
$$

**One repair preserves every original S-only path to every terminal in $W$
iff $L_w\cap M_z=\varnothing$ for each $w\in W$.** When possible, $M_z$
is the unique least such repair under inclusion. If the condition fails,
choose any $w\in W$ and $y\in L_w\cap M_z$ witnessing failure. Every
valid repair loses that same path $x\to y\to w$.

## Why the least repair decides the question

A [repair](src/protected_composition_paths.miz#L42) deletes exactly the first
edges indexed by $D\subseteq X$, giving $R_D=R\setminus(\{x\}\times D)$.
Use $R_D$ on both sides of the composition comparison. Equality at $(x,z)$
must be restored **and** an S-only path there must survive. A competing
$T$ edge may belong to $S$ as well.

1. [The repair criterion](src/protected_composition_paths.miz#L256) is
   $M_z\subseteq D\subseteq X$ and $L_z\not\subseteq D$. Since $L_z$ is
   nonempty and disjoint from $M_z$, [deleting $M_z$ works](src/protected_composition_paths.miz#L284).
   Every repair contains it.
2. [Remains and Removed](src/protected_composition_paths.miz#L357) track the
   same intermediate before and after deletion. The surviving set at $w$
   is $L_w\setminus D$. Thus $M_z$ loses exactly $L_w\cap M_z$, and each
   of those losses is forced. [Single](src/protected_composition_paths.miz#L463)
   gives the test for one terminal.
3. [Family](src/protected_composition_paths.miz#L524) expresses feasibility
   as the negation of [every repair failing](src/protected_composition_paths.miz#L84).
   A conflict supplies a terminal and a common intermediate. Without one,
   the same deletion $M_z$ works for all $w$ simultaneously. [Construct](src/protected_composition_paths.miz#L610)
   also proves the positive existential by exhibiting $M_z$. Any other
   least protecting repair contains $M_z$ and lies inside it, hence equals it.

The theorem quantifies over arbitrary $W$, including the empty family.
An empty $L_w$ imposes no restriction. Including $z$ is harmless because
$L_z\cap M_z=\varnothing$.

## Reachability can survive a forced loss

Take $X=\{a,b,c\}$, $S=\{(a,z),(b,w),(c,w)\}$ and $T=\{(b,z)\}$
with $w\ne z$. The least repair removes $(x,b)$ and keeps the path to
$z$ through $a$. Terminal $w$ remains reachable through $c$, yet every
repair loses its path through $b$. For a nonempty $L_w$, retaining **a**
witness requires $L_w\not\subseteq M_z$. Retaining **all** requires
disjointness. The theorem makes no composition equality claim at $w$.

## Exact sources and use

The isolated proof imports only the two Base leaves. The prior results
are rederived locally from the published sources.

- [#231 at 176e953](https://github.com/aabaa/mizar-evo-base/blob/176e9539608d4552011f6b23f444f83cd5066dc6/foundation/src/composition_difference_obstruction.miz#L49-L55)
  supplies lines 2–16 and the bounded loss hypothesis at local lines 115–118.
  Its witness construction (65–77) and S projection (129–152) appear with
  variable first relation at local lines 139–178. They yield the original
  competing path at 179–186 and the surviving S path at 261–270.
- [#264 at d41af3e](https://github.com/aabaa/mizar-evo-base/blob/d41af3e3b5e3f1637e0d8c51a5bafdc58026c2ea/foundation/src/minimal_composition_deletion.miz#L18-L78)
  supplies the exact definitions at 2–59, hypotheses at 115–118 and proof
  prefix (79–301) at 133–355. The new proof uses its edge law at 365,
  forced inclusion at 379, 499, 636 and 652, extinction at 489, and
  validity at 519, 608, 623, 640 and 669. The previous total-loss test
  alone cannot decide partial loss.

N6M02 remains STOP / NO-RETEST. No stopped result supplies a premise.

## Comparison record

The sole locked, offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` exited 0 with JSON success
and empty stderr. All seven input hashes were unchanged. The proof SHA-256
is `ea54c6dd2d71b8ffa3d4a4c24b172a4a62a6622b5f7cfa85949a748d9f5fd44f`.
The six-atom review of 99 justifications is static. No per-step trace
was emitted. A supplementary enumeration with three intermediates and
three terminals checked 1,277,952 terminal families at 319,488 lost pairs.
Formal admission remains on hold.
