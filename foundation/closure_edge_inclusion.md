# AR1 and AR2 · How edge inclusion changes a point closure

[ClosureEdgeInclusion](src/closure_edge_inclusion.miz#L53) compares two
supplied relations $R\subseteq S$ at the **same** input $U$. Write $xTy$
for membership of the ordered pair in $T$. For $T=R,S$ use the
[point tests](src/closure_edge_inclusion.miz#L6)

$$
\operatorname{sh}_T(y)\iff\forall u\,(u\in U\Rightarrow uTy),\qquad
\operatorname{cl}_T(x)\iff\forall y\,(\operatorname{sh}_T(y)\Rightarrow xTy).
$$

All points and attributes range over objects. In particular, if $U$ is
empty, every attribute is shared and passing requires every edge in that
row. If there are no shared attributes, every point passes. No set
representing either predicate is required.

## The two change witnesses

[Sharing persists](src/closure_edge_inclusion.miz#L74) because every
edge from a member of $U$ in $R$ is also in $S$.

**AR1 · Loss of a point**

$$
\operatorname{cl}_R(x)\land\neg\operatorname{cl}_S(x)
\iff \operatorname{cl}_R(x)\land
\exists y\,(\operatorname{sh}_S(y)\land\neg\operatorname{sh}_R(y)\land\neg xSy).
$$

A passing $R$ row already has every old shared edge in $S$.
[Only a newly shared attribute can fail](src/closure_edge_inclusion.miz#L112).
Conversely, the missing $S$ edge at any such attribute refutes the $S$ test.

**AR2 · Gain of a point**

$$
\operatorname{cl}_S(x)\land\neg\operatorname{cl}_R(x)
\iff \operatorname{cl}_S(x)\land
\exists y\,(\operatorname{sh}_R(y)\land xSy\land\neg xRy).
$$

A passing $S$ row has every old shared edge in $S$ because sharing
persists. [Failure in $R$](src/closure_edge_inclusion.miz#L149) therefore
identifies an added edge to an old shared attribute. Conversely, its
absence in $R$ refutes the $R$ test.

The two formal biconditionals use the negations of
[universal exclusions](src/closure_edge_inclusion.miz#L20). Each exclusion
says that every $y$ fails the displayed witness conjunction. The
[existential clauses](src/closure_edge_inclusion.miz#L199) also prove
that failure of each exclusion supplies a witness, with explicit
`take y` steps.

## Equality and the two sufficient conditions

[Equality at all points](src/closure_edge_inclusion.miz#L254) is equivalent
to absence of loss witnesses at every $R$ closure point and absence of
gain witnesses at every $S$ closure point. The guards matter. A row
failing both closures can have a missing new edge without losing membership.

The [two inclusions](src/closure_edge_inclusion.miz#L293) follow separately.

* If sharing agrees for every $y$, no newly shared attribute can witness
  a loss. Hence $\operatorname{cl}_R(x)\Rightarrow\operatorname{cl}_S(x)$.
* If $xRy\iff xSy$ for every $x$ and every $R$-shared $y$, no added old
  edge can witness a gain. Hence
  $\operatorname{cl}_S(x)\Rightarrow\operatorname{cl}_R(x)$, even when
  there are new shared attributes.

For example, take $U=\{u\}$ and the following complete rows for three
distinct points. All other rows are empty, and $p\ne q$.

| Point | Attributes in $R$ | Attributes in $S$ |
| --- | --- | --- |
| $u$ | $p$ | $p,q$ |
| $a$ | $p$ | $p$ |
| $b$ | none | $p,q$ |

Here $a$ is lost at $q$ and $b$ is gained at $p$. Thus edge inclusion
alone forces neither closure inclusion.

## Provenance and comparison scope

This original Base proof follows the [owner's AR1/2 statement](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8281860098).
Both unmerged sources below contain the identical SharedDef and PointDef
clauses on lines 5–17. The isolated module states them directly. No earlier
theorem is assumed or rerun.

* [#182 AC1/2, AttributeImplicationAndJoin](https://github.com/aabaa/mizar-evo-base/blob/7528fb6101fe191228f8912d3ea383ff227435da/foundation/src/attribute_implication.miz#L5-L17)
  compares inputs and their joint test at one relation. Its saved
  comparison passed with 64 justifications. Archive SHA-256
  `ebe37d6ab6e001d7a7369d3b4fa2d63eb67b98ef0ec88e7f80d60119cce66f62`.
* [#151 N8, CommonAttributeClosure](https://github.com/aabaa/mizar-evo-base/blob/3b23c5c1441de53194710e5b80e8c6df1625e44a/foundation/src/attribute_closure.miz#L5-L17)
  covers point closure laws and replacement of inputs at one relation.
  Its saved comparison passed with 81 justifications. Archive SHA-256
  `4b2942c58d334a97c8c03a7d91df9d7e0c727fa2b4fe051cc8dce109bf88ff01`.

The screen found no identical two-relation criterion among 895 statement
records, 179 legacy extracts and the reviewed Formal #39 ledger. N7's
maximal rectangles and B125's bounded constructors and correspondence
remain stopped. This local screen establishes no mathematical priority.

The sole locked, offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` returned success, exit 0,
with empty stderr. The two manifests, lockfile, Foundation lib.rs,
relations.miz, subset.miz and this module retained their hashes. All 56
justifications stayed within six atoms by static count. A separate bounded
enumeration checked 34,426 nested table pairs and 298,104 input cases.
Independent audit and formal admission remain pending.
