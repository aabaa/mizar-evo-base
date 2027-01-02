# N5M05 · Two outputs detect failure of the row law

[TwoOutputFailure](src/two_output_failure.miz#L144-L151) · [Owner request, item 5](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8293240391)

**A retained domain fails exactly when it contains a failing pair of distinct outputs.**
Every singleton is safe. Deleting outputs repairs the law exactly when the
deletions include at least one endpoint of every failing pair.

## Fixed data and statement

Keep the [original predicates](src/two_output_failure.miz#L6-L72).
The supplied relations satisfy $R\subseteq A\times B$, $S\subseteq B\times C$
and $T\subseteq A\times C$. The graph $S$ is total and single-valued on $B$.
For all objects $x,c$ the full image satisfies

$$xTc \iff \exists b\in B\,(xRb\land bSc).$$

Any two rows of $R$ agree on $B$ or are disjoint there.
For $D\subseteq C$, let $L(D)$ denote the same law for $T$ tested only on
$D$. Both $T$ and its exactness condition stay fixed, including outside $D$.

For $p,q\in C$ write $F(p,q)$ for $p\ne q$ and $\neg L(\{p,q\})$.
The [detection and deletion clauses](src/two_output_failure.miz#L115-L151) are

$$\neg L(D) \iff \exists p,q\in D\, F(p,q),$$

$$L(D) \iff \forall p,q\in C\, (F(p,q)\Rightarrow p\notin D\lor q\notin D).$$

Here $C\setminus D$ is the deletion set. Starting with a smaller domain
$U\subseteq C$ and retaining $D\subseteq U$ gives the same rule over pairs
in $U$, since pairs with an endpoint outside $U$ already miss $D$.

## How to recognize a failing pair

For the **same** $x,z\in A$, one column must belong to both image rows
and the other to exactly one. Either column can be common and either row
can own the other column. These witnesses are necessary and sufficient.
For every witnessing pair of keys, $R_x\cap R_z=\varnothing$ and $R_x\ne R_z$.

On a singleton, overlap forces agreement. Apply #216 to the two safe
singletons $\{p\}$ and $\{q\}$ with exact union $\{p,q\}$. Its two
orientations give precisely the column test above. If the source rows
agreed, every image path could keep its middle point when switching rows.
Exactness would force agreement at the distinguishing column. The source
law then gives disjointness without assuming injectivity.

A violation on $D$ supplies a common output $p$ and a distinguishing
output $q$ there. Their edge tests force $p\ne q$, so the singleton
argument gives a failing pair contained in $D$. Conversely, #202 applied
inside $D$ lifts a violation on any retained pair back to $D$. Thus a
safe domain must lose an endpoint of each failing pair, and hitting all
pairs rules out every violation. This also covers empty domains.

## Dependency map

The seven-input comparison permits the two shared imports. The proof
derives the needed parent results locally. The line numbers below refer
to [#216 at 88abcf2](https://github.com/aabaa/mizar-evo-base/blob/88abcf27c07ecc4f1a5a221de804a32637f67b77/foundation/src/recombine_outputs.miz)
and [#202 at 052b41a](https://github.com/aabaa/mizar-evo-base/blob/052b41a5e5d17b0df4e35ec23b0f771d1c24b5bf/foundation/src/output_restriction.miz).

| Parent lines | Local inference |
|---|---|
| #202 3–65, 79–85, 95 and #216 3–84, 93–104, 107–109 | [Data, row tests and crossings](src/two_output_failure.miz#L3-L112) preserve the original predicates. [Given](src/two_output_failure.miz#L144-L154) keeps all typing and map premises. |
| #202 111–163, 220–247 and #216 127–179, 238–265 | [Exact through Match](src/two_output_failure.miz#L157-L209) feed [Disjoint](src/two_output_failure.miz#L308-L335) at line 329 and [Pairs](src/two_output_failure.miz#L495-L506) at line 504. |
| #202 166–217 and #216 182–235 | [Difference](src/two_output_failure.miz#L212-L265) connects disagreement to a one-sided column on any cut at lines 487, 489, 597 and 758. |
| #216 268–465, 519–583 | [Recombine](src/two_output_failure.miz#L297-L574) splits overlap and agreement over the exact union. Lines 472–493 use both local laws. Lines 509–573 bind the same keys globally. |
| #216 106–116 | [Single and PairTest](src/two_output_failure.miz#L576-L640) reduce singleton tests, establish both inclusions and the union, then apply Recombine at lines 638–639. [Detect](src/two_output_failure.miz#L671-L745) uses the result at lines 729–735 before recording the endpoints. |
| #202 250–292 | [NoNew and Inherit](src/two_output_failure.miz#L764-L827) replace the parent cuts by $W\subseteq D$. [Necessary](src/two_output_failure.miz#L828-L852) uses $W=\{p,q\}$ at line 848. [Exclude](src/two_output_failure.miz#L854-L898) and [Complete](src/two_output_failure.miz#L746-L762) close both equivalences. |

## Comparison record

The sole locked offline comparison passed. Metadata and verification
exited 0 with empty stderr and verification returned `success=true`.
All seven inputs matched before and after both stages. The source audit
counted 190 justifications with at most six atoms and ten explicit
witness introductions. Counts are static. Processor identity uses the
saved provenance record and binary hash.

- Base `966bd357269e7e20ad62211fa444f634ef034749`
- Processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`
- Source SHA-256 `e1ba4a6d60e3e66a09550a05fc6599e27799221f6b8931df09977e45519b4e55`

The local archive `n5m05-two-output-failure.tar.gz` preserves both parent
checks, the prior-work screen, finite cases, source audit and raw run.
Independent review is pending. No admission, pin change or merge.
