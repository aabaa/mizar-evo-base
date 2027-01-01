# PT · Cofinal maximal points in a cross-closed subset

[CofinalProductMaximalPoints](src/cofinal_product.miz#L118) is an original
Base result. Let $U\subseteq A\times B$ satisfy the crossing rule
$(c,t),(s,d)\in U\Rightarrow(c,d)\in U$. Write $xRc$ and $ySd$ for
weak comparisons. The proof needs only reflexivity on occurring values.

The following conditions are equivalent, including for empty $U$.

* Each occurring first value lies below some maximal occurring first
  value. The same holds independently for second values.
* Every $(x,y)\in U$ has a maximal $(c,d)\in U$ with $xRc$ and $ySd$.

Testing every pair tests every occurring value. For instance, the first
test at $(x,y)$ depends only on $x$. The second test uses only $y$.
A maximal value has no different weakly larger competitor among those
that occur. Different source points can have different witnesses.

## Proof

[Forward](src/cofinal_product.miz#L195). Choose the two coordinate
witnesses $c,d$ for $(x,y)$. Their occurrences give independent pairs
$(c,t)$ and $(s,d)$. [Cross them](src/cofinal_product.miz#L145) to obtain
$(c,d)\in U$. A pair improving it would strictly improve at least one
of the two maximal coordinates. The original comparisons $xRc,ySd$
therefore exhibit a maximal point covering $(x,y)$.

[Converse](src/cofinal_product.miz#L352). Given any occurrence, take its
pair and a maximal pair $(c,d)$ covering it. For each $(a,b)\in U$,
[test the two crosses](src/cofinal_product.miz#L269). At $(a,d)$ the
edge $dSd$ rules out a strict improvement of $c$ by $a$. At $(c,b)$
the edge $cRc$ does the same for $d$ and $b$. The covering pair itself
witnesses both occurrences.

## Scope

The tests express the [#170 point conditions](https://github.com/aabaa/mizar-evo-base/blob/05ebd35cb532cef42726868385d4d048424a9c79/foundation/src/coordinate_maximality.miz#L44)
by ranging over pairs. Reflexivity makes weak coverage equivalent to
[the guard in #171](https://github.com/aabaa/mizar-evo-base/blob/0fd6653a0a310caed37c0e86c713b90012c6b3d5/foundation/src/cofinal_antichain.miz#L42)
in product form. A maximal point covers itself, and a different
covering pair strictly improves the source. Neither draft is imported.
PB2 compares against a supplied target set. Here the proof establishes
maximality inside $U$ without constructing a target set.

Two examples clarify the assumptions. On $\mathbb N\times\{0\}$ with
the usual orders both conditions fail. Without crossing, take
$U=\{(n,n):n\in\mathbb N\}$ with the usual order on the first axis and
equality on the second. Every pair is maximal, yet no first value is
maximal. These examples are supplemental.

## Local verification

The sole locked, offline verification succeeded with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` and seven unchanged inputs
across the run. Six came from Base `966bd357269e7e20ad62211fa444f634ef034749`.
The seventh was the new module. All 58 justifications fit the six-atom
limit by static count. Independent audit and admission remain open.
