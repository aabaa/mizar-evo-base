# Common directions and inclusion maximality

[CommonOrientation](src/common_orientation.miz#L152) is an original Base
result for [IO1 and IO2](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8280938392).
Let $R,S$ be partial orders on $A$ and supply $C\subseteq U\subseteq A$.
For distinct $x,y\in A$ assume

$$
(xRy\lor yRx)\iff(xSy\lor ySx).
$$

Write $P(x,y)$ for $xRy\land xSy$. The proof uses only this point
condition. A **shared link** between distinct points means $P(x,y)$ or
$P(y,x)$. For a comparable pair, each order chooses exactly one direction
by antisymmetry. This gives the [two pair tests](src/common_orientation.miz#L192).

| Distinct pair | Shared link | Directions flipped |
| --- | --- | --- |
| Incomparable in both | No | No |
| Comparable in both, same direction | Yes | No |
| Comparable in both, opposite directions | No | Yes |

## IO1

On an [R-chain](src/common_orientation.miz#L337), every distinct pair is
also S-comparable. The second row must hold everywhere for a P-chain,
and the third everywhere for a P-antichain. Both universal tests hold
on the empty set and on a singleton.

For a supplied P-chain, [adding an outsider](src/common_orientation.miz#L414)
preserves the chain exactly when it is R-comparable with every member
and the directions agree throughout. If all R-comparisons hold but
addition fails, some member witnesses a reversal. Without such a
witness every new pair would be shared. With an empty chain, any
outsider passes. With a singleton there is just one comparison to test.

## IO2

[Maximality](src/common_orientation.miz#L121) means inclusion maximality
in $U$. Test each $C\subseteq D\subseteq U$ and $x\in U$. If $D$ with
$x$ adjoined has the property, require $x\in C$. This tests every single
addition by taking $D=C$. It also rules out every proper extension $D$
by marking an arbitrary $x\in D\setminus C$. Conversely, maximality
forces every such mark to belong to $C$. Consequently the test also
forces $D\subseteq C$ for every passing extension.

Every R-antichain is a P-antichain. For such a subset,
[shared coverage](src/common_orientation.miz#L476) characterizes
P-maximality. An uncovered outsider can be added. A covered outsider
retains its witness in every superset of $C$, so no extension can
contain it. Every R-antichain extension would also be a P-antichain
extension, proving the converse transfer from P-maximality to R-maximality.

If the R-antichain is maximal, every outsider has at least one
R-comparison with $C$. [P-maximality fails](src/common_orientation.miz#L589)
exactly when some outsider reverses **all its R-comparisons** with
members of $C$. Incomparable members impose no condition. For example,
let $U=A=\{a,b,x\}$, with only $a<_R x$ and $x<_S a$ off the diagonal.
Then $\{a,b\}$ is R-maximal and admits $x$ under $P$, although $b$ is
incomparable with $x$ in both orders. The empty antichain is maximal
exactly when $U$ is empty.

Finally, every extension of a [P-chain](src/common_orientation.miz#L695)
as a P-chain is an R-chain. R-maximality therefore suffices for
P-maximality. No assertion concerns existence of maximal subsets or
maximal elements.

## Scope and comparison

[OC1, Base #180](https://github.com/aabaa/mizar-evo-base/pull/180)
at `ef37a8ae00cf2fa4ce99b300960139f89925e5f9` transfers properties
between R and S. The public diff matches the archived source
`b98c75cab9b5e6a49592d41dc5a87eb8f55b21a839554c47657f0434cceaee62`
(SHA-256). Its saved comparison succeeded and the owner recorded a
limited independent pass. This module repeats its three starting
definitions and proves the required transfers locally. No unmerged
theorem is imported. The local screen of 813 statement records found
no equivalent result. The one-order coverage test in
[W32](https://github.com/aabaa/mizar-evo-base/pull/140) does not
distinguish reversals. No prior stopped comparison was reopened.

The sole locked, offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned exit 0, JSON success
and empty stderr. Both manifests, the lockfile, Foundation `lib.rs`,
`relations.miz`, `subset.miz` and this module retained their hashes.
The static count put all 146 justifications within six atoms.
Separate enumeration on labelled carriers of sizes zero through five
checked 44,654 qualifying ordered pairs and 10,621,444 nested subset
cases using direct strict supersets. Independent audit of IO1 and IO2
and formal admission remain pending.
