# Recovering two corners from a diagonal

[DiagonalCornerRecovery](src/diagonal_corner_recovery.miz#L116-L126)
proves [Formal #39, N5M07](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8293240391).
Let $E,F$ be equivalences on $A$ with supplied products $P=E;F$ and
$Q=F;E$, acting left to right. Assume $P=Q$, $xPu$, $zPv$, $xPz$,
$\neg xEu$ and $\neg zFv$.

Write $M(r,s)$ for the predicate $y\in A\land rEy\land yFs$.
All four corners are inhabited. Choose any $a$ satisfying $M(x,z)$
and any $d$ satisfying $M(u,v)$. The table gives the full predicates
recovered from these choices.

| | Column $z$ | Column $v$ |
| --- | --- | --- |
| Row $x$ | $a\in M(x,z)$ | $M(x,v)=M(a,d)$ |
| Row $u$ | $M(u,z)=M(d,a)$ | $d\in M(u,v)$ |

Thus $aEbFd$ with $b\in A$ characterizes every upper-right candidate,
and $dEcFa$ with $c\in A$ characterizes every lower-left candidate.
The equalities test every object, including those outside $A$. Replacing
either or both representatives leaves both predicates unchanged.

If $xPm$, $xPn$, $mEn$ and $mFn$ together imply $m=n$, each of
the four predicates has exactly one witness. This [local condition and
singleton definition](src/diagonal_corner_recovery.miz#L91-L114)
allow arbitrary behavior in other $P$-classes. For example, on triples
of bits let $E$ compare the first bit and $F$ the second. Each corner
then has two witnesses, and changing the third bit of either diagonal
representative still recovers both witnesses of each missing corner.

## How the parent proofs enter

The six fixed Base files exclude the two parent articles. The new proof
uses the original definitions from
[Base #207](https://github.com/aabaa/mizar-evo-base/blob/628f5cde7594c7a379fb5945e7496e30428cb5e2/foundation/src/intermediate_equality.miz#L3-L96)
and [Base #218](https://github.com/aabaa/mizar-evo-base/blob/838c275fee2dc56d9c99b1421a0c12da439e3290/foundation/src/four_corners.miz#L90-L152).
It derives the needed implications locally. No new axiom, quotient
or choice function is used.

| New proof | Parent lines | Inference |
| --- | --- | --- |
| [Definitions](src/diagonal_corner_recovery.miz#L3-L89) | #207 3–45, 67–83, 86–88 and #218 89–96, 101–113, 118–120 | Use the same products, middle, joint edge, agreement, occupancy, coordinate and diagonal tests. The hypotheses reproduce #218 146–149. |
| [Product laws](src/diagonal_corner_recovery.miz#L127-L351) | #218 153–377 | Switch the inner $F,E$ segment through $Q=P$ to prove transitivity of $P$. |
| [Four paths](src/diagonal_corner_recovery.miz#L516-L612) | #218 721–735, 738–819 | Reverse $xPu$ into $uQx$, then obtain $xPv$, $uPz$ and $uPv$ by transitivity. Open all four products. |
| [Transport](src/diagonal_corner_recovery.miz#L461-L490) | #207 86–88, 93–96, 253–300 and #218 379–440 | Derive the sufficient direction of endpoint agreement directly. From $rEa$ and $dFs$ get $aEy\iff rEy$ and $yFd\iff yFs$ for arbitrary $y$. This avoids assuming the reconstructed paths are live. |
| [Recovery](src/diagonal_corner_recovery.miz#L614-L655) | #207 67–72 and #218 677–719, 922–934 | Apply transport to $xEa,dFv$ and $uEd,aFz$. The [coordinate law](src/diagonal_corner_recovery.miz#L417-L459) and both separations give $\neg aEd$ and $\neg aFd$. |
| [Comparison](src/diagonal_corner_recovery.miz#L493-L513) and [independence](src/diagonal_corner_recovery.miz#L656-L692) | #207 86–88 | Apply recovery again to $g,h$. Compare through $M(x,v)$ and $M(u,z)$ pointwise. |
| [Class membership](src/diagonal_corner_recovery.miz#L694-L731) and [uniqueness](src/diagonal_corner_recovery.miz#L733-L820) | #218 185–208, 375–377, 677–719 and #207 74–79 | Append $rEmFm$ to $xPr$ for each candidate. Apply the coordinate law to two selections from the same cell using $rEr$ and $sFs$ to get a joint edge. Collapse the two candidates only inside the class. Use $xPx$ and $xPu$ for the two rows. |

## Saved comparison

The prior-work screen covered 953 distinct statement entries and found
no duplicate or stopped objective. The sole locked, offline run used
Base `966bd357269e7e20ad62211fa444f634ef034749` and processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. It exited 0 with
`success=true`, empty stderr and all seven input hashes unchanged.
The static count covers 182 justifications with at most six atoms each.
The processor does not report per-step counts.

| Saved item | SHA-256 |
| --- | --- |
| #207 archive | `eeb639d90dcff3a7cd40faa7f4cebd6edfb0476c9c405b8fd34c85b51815ad06` |
| #218 archive | `c49bb8948963fb1f00b8260f8382c5e1336d2eef1565685d4c9fe05db119cd20` |
| diagonal_corner_recovery.miz | `8724babaec317ba7818cd5a3f2872e7c00699fcf62fa641c55c6b1c29da62a46` |

Independent saved-only audit is pending. All STOP, HOLD and NO-RETEST
decisions remain in force. No admission, pin change or merge.
