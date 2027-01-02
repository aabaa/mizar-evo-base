# N11M02 · When both removed points are indispensable

[TwoPointClosureRestoration](src/two_point_closure_restoration.miz#L108-L116)
fixes $R$ and takes $A=U'\subseteq U$, $B=V'\subseteq V$,
$W=U\cup V$, $W'=A\cup B$ and distinct $x,y\in W\setminus W'$.
The groups may overlap and other points may have been removed. A point
retained by either group is ineligible. All returns change only the input.

Write $pRt$ for $\langle p,t\rangle\in R$. An attribute $t$ is common
to $T$ if $pRt$ for every $p\in T$. A point belongs to $C(T)$ if it holds
every attribute common to $T$. Both tests range over all objects.
Let $N$ consist of the attributes common to $W'$ but not to $W$.
For $p\in\{x,y\}$ write $M_p=\{t\in N:\neg pRt\}$.
These are [predicates](src/two_point_closure_restoration.miz#L6-L106)
in the proof, so the notation requires no set of all attributes.

$$
\begin{aligned}
&C(W'\cup\{x,y\})=C(W),\\
&C(W'\cup\{x\})\ne C(W),\\
&C(W'\cup\{y\})\ne C(W)
\end{aligned}
\quad\Longleftrightarrow\quad
\begin{aligned}
&M_x\cup M_y=N,\\
&M_x\setminus M_y\ne\varnothing,\\
&M_y\setminus M_x\ne\varnothing.
\end{aligned}
$$

For example, let $U=\{r,x\}$, $V=\{r,y\}$ and $A=B=\{r\}$.
Suppose $r$ holds exactly $a,b,c$, $x$ holds only $b$ and $y$ holds
only $a$. Returning $y$ alone leaves $a$ common, excluding $x$.
Returning $x$ alone leaves $b$ common, excluding $y$. Both miss $c$,
which is allowed. Together they recover the original input. More
generally, the two exclusive misses alone do not ensure recovery.
If all three rows also hold $d$ and a further removed row lacks $d$,
then $d$ remains common after both returns and still excludes that row.

## Proof and prior results

This original Base proof derives the needed parts of the published
results locally. Its only imports are relations and subset.

1. [#253, SeparateInputCompression](https://github.com/aabaa/mizar-evo-base/blob/9ffd263060ad07c1a5b57791b1759bc71b278408/foundation/src/input_compression.miz#L69-L289)
   gives the union tests, original row inclusion and reversal between
   test inclusion and closure inclusion. [Sharing, Own and Restriction](src/two_point_closure_restoration.miz#L121-L205)
   establish those starting facts. [Preserve](src/two_point_closure_restoration.miz#L226-L248)
   uses both subset hypotheses and the returning row's original membership.
   The separate reduction equalities used in the second part of #253
   are unnecessary here.
2. [#272, RestoreCompressedClosure](https://github.com/aabaa/mizar-evo-base/blob/ac0048439f80edd4eb6d31d6ed5c09b4b17c9a68/foundation/src/restore_compressed_closure.miz#L29-L64)
   tests a return by conjoining compressed sharing with the row's edge.
   [ReturnTest](src/two_point_closure_restoration.miz#L207-L215)
   is applied twice in [PairTest](src/two_point_closure_restoration.miz#L250-L275).
   Thus exactly the new tests held by both rows survive. Every old test
   survives, so the new closure is contained in the old one.
   [Recover and Lift](src/two_point_closure_restoration.miz#L277-L375)
   apply #253's criterion to the returned input. Equality forces each
   original row to pass every surviving test. Conversely, if each
   surviving test was old, every old closure point passes it.
   [Necessary and Sufficient](src/two_point_closure_restoration.miz#L377-L417)
   therefore give equality exactly when the misses cover $N$.
3. [Single](src/two_point_closure_restoration.miz#L419-L432) sets both
   return slots to the same removed row, recovering #272's equivalence.
   Under coverage, if no attribute is missed only by $p$, then $q$
   misses every new attribute and restores alone. [Critical](src/two_point_closure_restoration.miz#L490-L543)
   uses this implication to force an exclusive witness when $q$ fails.
   The witness lies in the graph range because $q$ holds it, as shown
   by the two explicit witness steps. The coverage test itself is
   unrestricted, including when $W'$ is empty.
4. Conversely, [Loss](src/two_point_closure_restoration.miz#L434-L488)
   uses #272's return test to show that an exclusive miss by $p$ excludes
   $p$ itself from both $C(W')$ and $C(W'\cup\{q\})$, even though
   $p\in C(W)$. [Both orientations](src/two_point_closure_restoration.miz#L545-L608)
   give the equivalence and indispensability. [Distinct](src/two_point_closure_restoration.miz#L609-L626)
   proves that any two opposite witnesses differ because $x$ lacks
   the first attribute and holds the second.

## Comparison status

The sole locked, offline run on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` passed with exit 0 and
empty stderr. All seven input hashes stayed unchanged. The structural
check counted 140 justifications with at most six atoms each.
A separate finite check covered 2,674,044 cases, including 136,440
where both returns were indispensable. Independent audit is pending.
No admission or pin change was made.
