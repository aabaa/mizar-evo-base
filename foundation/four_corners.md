# Four simultaneous middle points

[FourCorners](src/four_corners.miz#L145-L152) addresses
[Formal #39, N4M04](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8291936260).
Let $E,F$ be equivalences on $A$ and let the supplied products
$P=E;F$ and $Q=F;E$ agree, with the left factor acting first. Assume
$xPu$, $zPv$, $xPz$, $\neg xEu$ and $\neg zFv$. Write
$M(r,s)=\{m\in A:rEm\land mFs\}$ for the forward middle predicate.

| | Column $z$ | Column $v$ |
| --- | --- | --- |
| Row $x$ | $a\in M(x,z)$ | $b\in M(x,v)$ |
| Row $u$ | $c\in M(u,z)$ | $d\in M(u,v)$ |

All four predicates are inhabited and pairwise disjoint. One can take
$a,b,c,d$ simultaneously. For **every** such tuple, two entries are
$E$-equivalent exactly when they share a row and $F$-equivalent exactly
when they share a column. The [grid predicate](src/four_corners.miz#L111-L128)
lists all six unordered pairs. Both diagonals fail both relations.
Symmetry covers reversed pairs and reflexivity covers each point itself.

For example, take triples of bits with $E$ comparing the first bit and
$F$ the second. Both products are universal. With $x=z=(0,0,0)$ and
$u=v=(1,1,0)$, each cell has two possible middle points. The third bit
can vary independently in each cell. The proof uses only object witnesses
and pointwise predicates, with no quotient or choice function.

## Where the prior results enter

The fixed input layout excludes the earlier articles. The proof uses
[Base #207](https://github.com/aabaa/mizar-evo-base/blob/628f5cde7594c7a379fb5945e7496e30428cb5e2/foundation/src/intermediate_equality.miz#L3-L88)
lines 3–88 verbatim, including
[Base #197](https://github.com/aabaa/mizar-evo-base/blob/f7eb749362ac7bb2e6c5ead05085d6b3f1cc5e28/foundation/src/cross_saturation.miz#L3-L80)
lines 3–45 and 60–80. It derives the needed conclusions locally.

| Proof step | Prior lines | Application |
| --- | --- | --- |
| [Product laws and transitivity](src/four_corners.miz#L158-L377) | #197 12–44, B99 121–158 and 400–561 | In $xEaFyEbFz$, the inner path gives $aQb$. Use $P=Q$ to get $aEcFb$. Then $xEcFz$ by transitivity of each factor. |
| [Full carrier](src/four_corners.miz#L379-L492) | #197 63–79, 202–269, #207 104–234 | Take both cuts equal to $A$. A live path has a witness. Any representative recovers its entire class by the joint $E,F$ test. |
| [Overlap implies agreement](src/four_corners.miz#L495-L626) | #207 236–370 | Apply both class laws at the same representative and test point. Both predicates are false off $A$. |
| [Equality criterion](src/four_corners.miz#L629-L674) | #207 253–300, 372–459 | A left witness lies in the right group iff both endpoint tests pass. Agreement transfers that witness. Conversely, a transferred witness gives overlap and hence agreement. Only then introduce failure of the endpoint test. |
| [Four paths](src/four_corners.miz#L721-L819) | #197 12–16, 31–44 | Reverse $xPu$ into $uQx$, hence $uPx$. Apply transitivity of $P$ at $(x,z,v)$, $(u,x,z)$ and $(u,z,v)$. Read all four forward products. |
| [Six exclusions](src/four_corners.miz#L821-L867) | #207 90–96 | The two horizontal pairs fail the column test. The other four pairs fail the row test. This excludes every common middle. |
| [Arbitrary selections](src/four_corners.miz#L677-L719) and [six pair tests](src/four_corners.miz#L869-L987) | #197 202–269, #207 121–173 | For $m\in M(r,s)$ and $n\in M(t,w)$, transport gives $mEn\iff rEt$ and $mFn\iff sFw$. Use the two separations, symmetry at $(v,z)$ and loops on the endpoints. |
| [Simultaneous witnesses](src/four_corners.miz#L989-L1057) | #197 31–36 | Open the four paths in order. Apply the universal pattern to those same four points and take them together on line 1043. |

## Saved comparison

The screen covered 938 distinct statement entries. It found no duplicate
or stopped objective. In particular N3M08 concerns domain reconstruction
for injective graphs. The B99 argument here uses only two factors.

The first and only locked, offline comparison used Base
`966bd357269e7e20ad62211fa444f634ef034749` and processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. It exited 0 with
`success=true`, empty stderr and seven unchanged input hashes.
The static count covers all 226 justifications with a maximum of six
atoms. The processor emits no per-step counts.

| Saved item | SHA-256 |
| --- | --- |
| #197 comparison archive | `770ad4fb62709fbf2b1b2cac53957337ed0343d69997c24061c5493ae3a83271` |
| #207 comparison archive | `eeb639d90dcff3a7cd40faa7f4cebd6edfb0476c9c405b8fd34c85b51815ad06` |
| B99 equivalence_composition.miz | `3a1cf93a961608cb65ef993a78db89ad66d06087145b0b35d954002e2eedb916` |
| N4M04 four_corners.miz | `06f1f4a500419852f728e2c5d79598b0b3a0aa2f79d54d0fcd574d85d6c14906` |

Independent saved-only review is pending. All STOP, HOLD and NO-RETEST
decisions remain in force. No admission, pin change or merge.
