# B99 · Composition of two equivalence relations

Let $E,F$ be equivalence relations on the same set $A$. Write $P=E;F$
and $Q=F;E$, where $xPz$ means that some $m\in A$ satisfies $xEmFz$.

[EquivalenceComposition](src/equivalence_composition.miz#L81) proves

$$
P\text{ is symmetric}
\iff P=Q
\iff P\text{ is an equivalence on }A
\iff P\text{ is transitive}.
$$

The theorem accepts any two graphs satisfying the
[composition law](src/equivalence_composition.miz#L39).
[BoundedSquareComposition](src/equivalence_composition.miz#L53)
constructs each graph by Separation on $A\times A$. Apply it once
with factors $E,F$ and once with $F,E$. The bound excludes nonpairs
and pairs outside the carrier. This construction needs no equivalence
laws. The proof is original Base material and imports only the parent
modules `.relations` and `.subset`.

## Witnesses

* [Reflexivity](src/equivalence_composition.miz#L159) holds because
  $xExFx$ uses $x$ itself as the middle point.
* [Reversal](src/equivalence_composition.miz#L180) preserves the witness.
  From $xEmFz$ obtain $zFmEx$ by symmetry of both factors. Reversing
  again gives the converse, so $xPz\iff zQx$.
  If $P$ is symmetric, $xPz\iff zPx\iff xQz$.
  [Both bounds](src/equivalence_composition.miz#L275) extend this
  agreement to all members, proving $P=Q$.
* [Equality implies transitivity](src/equivalence_composition.miz#L401).
  Given $xPy$ and $yPz$, open witnesses $a,b$ to get $xEaFyEbFz$.
  Now $y$ witnesses $aQb$. Since $Q=P$, take $c$ with $aEcFb$.
  Transitivity in $E$ gives $xEc$, and transitivity in $F$ gives $cFz$.
  Thus $c$ witnesses $xPz$.
* [Transitivity implies symmetry](src/equivalence_composition.miz#L307).
  To show $Q\subseteq P$, start with $xFmEz$. Reflexivity supplies
  $xExFm$ and $mEzFz$, so $xPm$ and $mPz$. Transitivity gives $xPz$.
  Now reverse any $P$ edge into $Q$ by factor symmetry and use the
  inclusion to obtain the reverse edge in $P$.

Since $P$ is bounded and reflexive, symmetry and transitivity together
give [exactly the equivalence condition](src/equivalence_composition.miz#L562).
Every witness is local. The argument includes $A=\varnothing$.

For a noncommuting example take the partitions $01|2$ and $0|12$ of
$\{0,1,2\}$, with digits in the same block related. Then $0P2$ via $1$,
while $2P1$ and $1P0$ hold but $2P0$ fails. In contrast, the partitions
$01|23$ and $02|13$ commute. Here $0P3$ uses $1$ and $0Q3$ uses $2$,
so switching the factors can require a different middle point.

## Local verification

The sole locked, offline comparison passed on Base
`966bd357269e7e20ad62211fa444f634ef034749`. Metadata and verification
both exited 0 with empty stderr. Verification reported `success=true`.
All seven input files retained their SHA-256 digests.

| Item | Identity |
| --- | --- |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Supplied executable SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Module SHA-256 | `3a1cf93a961608cb65ef993a78db89ad66d06087145b0b35d954002e2eedb916` |

The six-atom limit is documented in the pinned kernel source. The
verifier emits no per-step atom counts. Separate Python checks covered
all 44,169 ordered pairs of equivalences on labeled carriers of sizes
zero through six. Of these, 8,465 commuted and 35,704 did not.

The prior screen retained all 18 stopped series among 334 saved
comparisons. No previous test was replayed. This local result awaits
independent review.
