# M04 · The least addition to two boxes

[MinimalBoxFill](src/minimal_box_fill.miz#L91-L102) is an original Base
result for [Formal #39, item M04](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8289254809).
Let the four axes be nonempty and let the supplied boxes have the pair
membership laws of $R=I\times J$ and $S=K\times L$. Write

$$
A=(I\cup K)\times(J\cup L),\qquad
P=(I\setminus K)\times(L\setminus J),\qquad
Q=(K\setminus I)\times(J\setminus L).
$$

These symbols abbreviate tests on an arbitrary ordered pair. All
inclusions and equalities below concern such pairs. The proof constructs
no set, relation, difference, union or projection.

**[Exact missing pairs](src/minimal_box_fill.miz#L109-L127).**
Inside $A$, if $x\in I$ and $(x,y)$ misses both boxes, then
$y\notin J$, hence $y\in L$ and $x\notin K$. This gives $P$.
If $x\notin I$, then $x\in K$, hence $y\notin L$ and $y\in J$,
giving $Q$. Conversely each test excludes both boxes, and the two tests
disagree on membership in $I$. Thus $P$ and $Q$ are disjoint from each
other and from both boxes, and $R\cup S\cup P\cup Q=A$. The boxes
may overlap and either or both missing regions may be empty.

**[Forced pairs](src/minimal_box_fill.miz#L129-L254).**
Let $H$ contain both boxes and be cross-closed, so that
$(x,t),(u,y)\in H$ force $(x,y)\in H$. The proof uses the equivalent
condition that every appearing first coordinate pairs with every
appearing second coordinate. The two partners need not coincide.

| Pair under test | Row in $H$ | Column in $H$ | Uses in the proof |
| --- | --- | --- | --- |
| $(x,y)\in P$ | $(x,t)\in R$ for $t\in J$ | $(u,y)\in S$ for $u\in K$ | FromI, FromL |
| $(x,y)\in Q$ | $(x,t)\in S$ for $t\in L$ | $(u,y)\in R$ for $u\in I$ | FromK, FromJ |

Nonemptiness supplies just these partners. Inclusion moves their pairs
into $H$ before closure is applied. Thus every such $H$ contains both
missing regions, even if it extends beyond $A$.

**[Least addition](src/minimal_box_fill.miz#L256-L305).**
For each supplied $D$ the exact pair test gives

$$
A\subseteq R\cup S\cup D
\quad\Longleftrightarrow\quad P\subseteq D\ \land\ Q\subseteq D.
$$

Every missing pair must be covered by $D$ alone. Conversely these pairs
exhaust what the boxes leave uncovered. Thus the union of the two tests
is least by inclusion. No closure or upper bound is required of $D$.
Pairs outside $A$ do not count against coverage.

## Pointwise dependencies

The seven inputs allow one new article. It imports only the existing
relations and subset modules. The following links identify the fixed
Base sources compared with the local archives.

* [#172 BX1](https://github.com/aabaa/mizar-evo-base/blob/8664cf94ee3ddc5a27a154d7c39169389240db55/foundation/src/box_union.miz#L92-L98)
  assumes two total orders and nonempty intervals. It tests when the
  boxes alone fill the axes and gives a witness for each failed clause.
  Those hypotheses are unavailable here. M04 derives the needed pair
  laws locally and quantifies over **every** missing pair. It neither
  assumes nor recounts that existential conclusion.
* [#170 PB3](https://github.com/aabaa/mizar-evo-base/blob/05ebd35cb532cef42726868385d4d048424a9c79/foundation/src/coordinate_maximality.miz#L6-L25)
  supplies the occurrence formulation of rectangularity. Its maximality
  theorems and order assumptions play no role.

| Donor lines | M04 lines | Dependency |
| --- | --- | --- |
| #172 17–20, 30–35 | [6–16](src/minimal_box_fill.miz#L6-L16) | Exact HasPointDef and BoxDef. Lines 119, 121, 153, 182 unfold the boxes and 157, 186 supply partners. |
| #172 52–58, 60–65 | [18–31](src/minimal_box_fill.miz#L18-L31) | Exact FirstOccursDef and SecondOccursDef record transported pairs at 171 and 200. |
| #172 39–42, 70–87, 175–178, 229–244 | [61–89](src/minimal_box_fill.miz#L61-L89), [110–126](src/minimal_box_fill.miz#L110-L126) | Keep the axes test and the four coordinate literals of line 79. Swap the two boxes for the reverse orientation. Split derives absence and exact fill from both box laws. |
| #172 250–259, 267–304, 331–356 | [146–244](src/minimal_box_fill.miz#L146-L244) | Row and Column rederive the partner argument with the additional inclusion steps at 164–169 and 193–198. Lines 211–243 specialize it to both boxes. |
| #170 6–25 | [34–53](src/minimal_box_fill.miz#L34-L53), [134–136](src/minimal_box_fill.miz#L134-L136), [245–251](src/minimal_box_fill.miz#L245-L251) | Exact definitions. Unfold both occurrence vocabularies at 246 and 248 to apply Mix. |
| M04 Split | [259–304](src/minimal_box_fill.miz#L259-L304) | Necessary and Sufficient apply the same partition at 277 and 299 independently of Forced. |

## Comparison record

The sole native comparison passed on processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` with `--locked --offline`,
exit 0 and empty stderr. The workspace manifest and lockfile, Foundation
manifest, lib.rs, relations.miz and subset.miz came unchanged from Base
`966bd357269e7e20ad62211fa444f634ef034749`. The seventh input was this
article, SHA-256
`f73eedbe13f4b0838e6c434a16717fe24952c10fc639fac5842ba10acd32f265`.
All seven hashes were unchanged afterward. The static check counted
56 justifications with at most six atoms. The native success message
does not report an atom count. This comparison makes no formal admission.
