# When two lexicographic intervals cover the whole product

[LexUnionWholeProduct](src/lex_union_whole_product.miz#L150-L163) is an
original Base result for N12M06. Let $R,S$ be total orders on $A,B$.
Take $(a,u),(b,v)\in A\times B$ with $a<_R b$ and $u<_S v$. Write
$I=[a,b]_R$ and $J=[u,v]_S$. Between these same endpoints let $L$ be
the closed lexicographic interval with first-coordinate priority and $M$
the one with second-coordinate priority. Both store points as $(x,y)$.

$$
U=L\cup M=A\times B \quad\Longleftrightarrow\quad I=A\ \land\ J=B.
$$

The distinction from [Base #291](https://github.com/aabaa/mizar-evo-base/blob/1352fb79fa0c42d83afc1f07a2829cac99e0fd0a/foundation/src/minimum_lex_product_envelope.miz#L153-L178)
is that the least containing product is always the whole grid under these
strict bounds. The union may still miss points. For example, take
$A=\{0,1,2\}$ and $B=\{0,1\}$ in increasing order, with endpoints $(1,0)$
and $(2,1)$. The union contains $(0,1)$ and misses $(0,0)$ even though $J=B$.

## Finding a missing point

For **every** coordinate outside its axis interval, the
[endpoint rules](src/lex_union_whole_product.miz#L127-L148) give two grid
points. Exactly one belongs to the union.

| Exterior coordinate | Missing from both | Present in the union |
| --- | --- | --- |
| $x<_R a$ | $(x,u)$ | $(x,v)\in M$ |
| $b<_R x$ | $(x,v)$ | $(x,u)\in M$ |
| $y<_S u$ | $(a,y)$ | $(b,y)\in L$ |
| $v<_S y$ | $(b,y)$ | $(a,y)\in L$ |

For example, $x<_R a$ excludes the entire row from $L$. At $(x,u)$ the
lower comparison in $M$ ties on $u$ and would require $a\le_R x$.
At $(x,v)$ the lower comparison succeeds because $u<_S v$, and the upper
one succeeds because $x\le_R b$. This works even for adjacent endpoints.

## Dependencies and proof

The seven-input article imports only relations and subset. It rederives
the needed implications locally. The [definitions](src/lex_union_whole_product.miz#L5-L125)
and hypotheses follow
[Base #279](https://github.com/aabaa/mizar-evo-base/blob/63fa87878845ac9d44c0d39202a4ae6dd0ed331d/foundation/src/lex_interval_inclusion.miz#L146-L184)
and #291. As in #291, the two implications in `sides` use the negated
`fits` tests. The added inequalities express nondegeneracy under the two
weak bounds. The names $P=I\times J$, $U=L\cup M$ and $G=A\times B$
impose no coverage assumptions.

* **Full axes imply coverage.** The two sufficient implications from #279
  give $L\subseteq M$ if $a=b$ or $J=B$, and $M\subseteq L$ if $u=v$
  or $I=A$. [FirstClear and SecondClear](src/lex_union_whole_product.miz#L762-L817)
  use $P=L\cap M$. [Line 832](src/lex_union_whole_product.miz#L827-L860)
  applies both implications to derive the sufficient direction of
  [#291's ExactUnion](https://github.com/aabaa/mizar-evo-base/blob/1352fb79fa0c42d83afc1f07a2829cac99e0fd0a/foundation/src/minimum_lex_product_envelope.miz#L1427-L1463).
  When $I=A$ and $J=B$, [line 873](src/lex_union_whole_product.miz#L864-L876)
  applies that result to obtain $U=P$, and substitution gives $P=G$.
* **An exterior coordinate leaves a gap.** [Priority](src/lex_union_whole_product.miz#L888-L898)
  extracts the necessary axis bounds from Pairs. Thus only $M$ can
  contribute at $x\notin I$ and only $L$ at $y\notin J$.
  [Rows](src/lex_union_whole_product.miz#L928-L1009) and
  [Columns](src/lex_union_whole_product.miz#L1086-L1167) apply
  [#291's Endpoints](https://github.com/aabaa/mizar-evo-base/blob/1352fb79fa0c42d83afc1f07a2829cac99e0fd0a/foundation/src/minimum_lex_product_envelope.miz#L294-L371)
  at lines 950 and 1108. At least one endpoint succeeds.
  [Separate](src/lex_union_whole_product.miz#L367-L392), used at lines
  965 and 1123, shows why both cannot succeed. The two ties together
  would put the exterior coordinate inside its interval.
* **Coverage forces both axes.** [#279's Coverage](https://github.com/aabaa/mizar-evo-base/blob/63fa87878845ac9d44c0d39202a4ae6dd0ed331d/foundation/src/lex_interval_inclusion.miz#L515-L574)
  supplies an exterior coordinate from either failed equality.
  [RowGap](src/lex_union_whole_product.miz#L1011-L1056) and
  [ColumnGap](src/lex_union_whole_product.miz#L1169-L1214) use it at
  lines 1019 and 1177. Lines 1051 and 1209 apply
  [Omission](src/lex_union_whole_product.miz#L457-L495) to take the missing
  pair as a witness in $G\setminus U$. [Exact](src/lex_union_whole_product.miz#L1216-L1249)
  uses that witness to rule out $U=G$ and combines the two directions.
