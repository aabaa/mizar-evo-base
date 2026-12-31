# Lexicographic order and reflection of totality

[LexicographicOrder](src/lexicographic_order.miz#L64) is an original Base
result for two supplied partial orders $R$ on $A$ and $S$ on $B$.
Write $a <_R b$ for $a \le_R b$ and $a \ne b$. For points of $A\times B$,
[LexDef](src/lexicographic_order.miz#L42) gives the pointwise comparison

$$
(a,u) \le_{\mathrm{lex}} (b,v)
\iff a <_R b \lor (a=b \land u \le_S v).
$$

The proof uses coordinates throughout and constructs no relation family.
The product order requires both $a \le_R b$ and $u \le_S v$. For example,
on two copies of the chain $0<1$, the points $(0,1)$ and $(1,0)$ are
incomparable in the product order, while $(0,1)<_{\mathrm{lex}}(1,0)$.
Incomparable first coordinates stay incomparable in lexicographic order.

## Partial order

[Project](src/lexicographic_order.miz#L106) shows that every lexicographic
comparison gives $a\le_R b$, using reflexivity of $R$ in the tie case.

* [Reflexivity](src/lexicographic_order.miz#L123) follows from $u\le_S u$.
* [Antisymmetry](src/lexicographic_order.miz#L134) follows by projecting
  both directions. Antisymmetry of $R$ gives $a=b$, so both comparisons
  use the tie branch. Antisymmetry of $S$ then gives $u=v$.
* [Transitivity](src/lexicographic_order.miz#L175) starts with
  $a\le_R b\le_R c$. If $a\ne c$, the strict first comparison suffices.
  If $a=c$, antisymmetry forces $a=b=c$. The two ties give
  $u\le_S v\le_S w$, hence $u\le_S w$.

## Totality and the empty carriers

The theorem proves the exact criterion

$$
\operatorname{Total}(\mathrm{lex}) \iff
 A=\varnothing \lor B=\varnothing \lor
 (\operatorname{Total}(R) \land \operatorname{Total}(S)).
$$

[For sufficiency](src/lexicographic_order.miz#L239), any actual point
$(a,u)$ witnesses that both carriers are inhabited. Thus both orders
are total under the right-hand condition. Compare the first coordinates
and use the second comparison only on equality.

For necessity, assume lexicographic totality. Each reflection uses only
a point of the opposite carrier.

| Supplied point | Comparison on the slice | Consequence |
| --- | --- | --- |
| [$u\in B$](src/lexicographic_order.miz#L311) | $(a,u)\le_{\mathrm{lex}}(b,u)\iff a\le_R b$ | $R$ is total on $A$ |
| [$a\in A$](src/lexicographic_order.miz#L365) | $(a,u)\le_{\mathrm{lex}}(a,v)\iff u\le_S v$ | $S$ is total on $B$ |

If either carrier is empty, there are no pairs to compare. All the laws
hold vacuously. For example, take $A$ to be a two-point antichain with
the equality order and $B$ empty. Lexicographic totality holds although
$R$ is not total. Swapping the factors shows why the other reflection
also needs its point.

## B143 comparison

The sole locked, offline comparison with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned exit 0, JSON success
and empty stderr. All seven frozen input hashes and the binary digest
were unchanged. The six supporting files matched B144, B142 and Base
`966bd357269e7e20ad62211fa444f634ef034749`. The proof root imports only
`.relations` and `.subset`.

The static review covered 69 justifications, with seven at the six-atom
limit. The command reports no runtime atom counts or per-step certificate.
Formal admission remains pending. Prior stops remain in force.

Source SHA-256
`eaeb576229933134b1d3821f418514557405a72d31891efb36ec90cd77c32893`.
