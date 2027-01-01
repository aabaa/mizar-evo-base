# Repairing a chain by deleting one member

[ChainOneDeletion](src/chain_one_deletion.miz#L115) is an original Base result
for [N2M08](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8289282210).
Let $R,S$ be partial orders on $A$ with the same comparable pairs of distinct
points. Supply an $R$-chain $C\subseteq A$. For distinct $x,y\in C$, a
**reversal** means $xRy$ and $ySx$, or $yRx$ and $xSy$. Excluding the
diagonal matters because both orders are reflexive.

For $p\in C$, call deletion of $p$ a repair if every distinct pair in
$C\setminus\{p\}$ has a direction common to both orders. The
[definition](src/chain_one_deletion.miz#L89) tests the surviving pairs
directly. It needs no set constructor for the remainder or the common order.

* **Deletion criterion.** Deleting $p$ repairs the chain exactly when every
  reversed pair in $C$ has $p$ as an endpoint.
* **With a reversal.** Fix any reversed pair $\{a,b\}$. Every repair lies
  in $\{a,b\}$. Both deletions work exactly when this is the only
  unordered reversed pair.
* **Without a reversal.** Every member works. For the empty chain there is
  no member to supply. Deleting the sole member of a singleton leaves the
  empty chain.

## Dependencies and proof

The seven-input comparison uses the local definitions and point arguments
below. Neither donor theorem is an assumption or an extra import.

| Exact Base donor | Use in this proof | Archive SHA-256 |
| --- | --- | --- |
| [#180 OC1](https://github.com/aabaa/mizar-evo-base/blob/ef37a8ae00cf2fa4ce99b300960139f89925e5f9/foundation/src/comparability_invariance.miz#L101) | [Pairs](src/chain_one_deletion.miz#L130) and [Rule](src/chain_one_deletion.miz#L171) transfer comparability on distinct members of $A$. | `2617e4057eb5b35aa0f902b94dac9164242a022028fed39900f5c1bd89b5b5c6` |
| [#185 IO1](https://github.com/aabaa/mizar-evo-base/blob/18a9587b2e9a1b744b74d59dd46aab27a65e90ba/foundation/src/common_orientation.miz#L213) | [Links and Same](src/chain_one_deletion.miz#L174) use the chain and common-direction definitions and both antisymmetry laws. | `a177dd794165d4015d13c55d685e41bcdc654162a97b69c3e3a0c4480bed1e93` |

For any distinct members $x,y$, the chain gives an $R$-comparison.
OC1 supplies the $S$-comparison. Antisymmetry leaves exactly one direction
in each order. IO1 identifies a shared link with an $R$-link whose
directions agree. Thus the pair has a shared link exactly when it does
not reverse. [Local](src/chain_one_deletion.miz#L153) applies this test
to the pair surviving deletion. A reversal survives exactly when neither
endpoint is $p$. Quantifying over the pairs gives both implications.

[Fixed](src/chain_one_deletion.miz#L232) first applies the criterion to
$\{a,b\}$ itself. If both endpoints repair, every reversal contains
both $a$ and $b$. Since $a\ne b$, they must occupy different positions.
The proof retains [both orderings](src/chain_one_deletion.miz#L85).
Conversely either ordering contains both endpoints, so the criterion
gives both repairs. [Clear](src/chain_one_deletion.miz#L334) handles the
case without a reversal independently.

For example, take $1<_R2<_R3$. The following $S$-orders illustrate why
the candidate restriction alone does not guarantee a repair.

| Increasing order in $S$ | Reversed pairs | Repairs |
| --- | --- | --- |
| 1, 2, 3 | None | 1, 2, 3 |
| 2, 1, 3 | 12 | 1, 2 |
| 2, 3, 1 | 12, 13 | 1 |
| 3, 2, 1 | 12, 13, 23 | None |

Here 12 denotes the unordered pair $\{1,2\}$, and similarly for 13 and 23.
All pairs are tested, including 13. No cover assumption, maximality,
selection principle or general existence statement is used.

## Comparison record

The first and only locked, offline comparison used Base
`966bd357269e7e20ad62211fa444f634ef034749` and processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. It returned exit 0, JSON
success and empty stderr. All seven inputs retained their hashes. The
static counter found 65 justifications with at most six atoms each.

A separate enumeration on labelled carriers of sizes zero through five
tested 44,654 ordered pairs of partial orders with the same comparability,
967,917 chains, 2,108,027 individual deletions and 902,720 choices of a
fixed unordered reversal. The comparison is closed. Independent audit
and formal admission remain pending.
