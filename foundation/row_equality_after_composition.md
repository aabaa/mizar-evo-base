# B75 · Row equality after composition

Original Base draft for [Formal #39, B75](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8246704544).
[Public theorem and proof](src/row_equality_after_composition.miz#L51)

Let $R\subseteq A\times B$ and $S\subseteq B\times C$. Write $R_x$
for the row of $x$ and $T=S\circ R$. The proof uses the edge test
$xTc\iff\exists b\,(xRb\land bSc)$ directly. For all $x,y\in A$,

$$R_x=R_y\quad\Longrightarrow\quad T_x=T_y.$$

The reverse implication holds for a total injection $S$ on $B$. More
generally, it holds for any relation $S$ satisfying

$$\forall b\in B\;\exists c\in C\quad
 bSc\;\land\;\forall d\,(dSc\Rightarrow d=b).$$

The public statement says that $bSc$ and any two sources of $c$ agree.
These conditions are equivalent to the displayed test because $b$ itself
is a source. Both relations may have multivalued rows in this last result.

## Proof

[Transfer a path](src/row_equality_after_composition.miz#L84).
If $xRb$ and $bSc$, equality of the first rows gives $yRb$. The same $b$
witnesses $yTc$. Interchanging the sources proves the other inclusion.
This argument covers empty rows and requires no condition on $S$ beyond
its given type.

[Read a private output](src/row_equality_after_composition.miz#L114).
Fix $b\in B$ and let $c$ be any private output for this $b$. For every
source $a$,

$$aRb\quad\Longleftrightarrow\quad aTc.$$

The forward direction uses $b$ as the middle point. In the other
direction a witness $d$ gives $aRd$ and $dSc$. Privacy forces $d=b$.
[Apply this test twice](src/row_equality_after_composition.miz#L269)
to get $xRb\iff xTc\iff yTc\iff yRb$. Outside $B$ both first edges
are false by the bound on $R$. The witness $c$ is local to the argument
for one $b$, so no choice function or inverse relation is required.

[For a total injection](src/row_equality_after_composition.miz#L158),
totality supplies an output for each $b$ and injectivity makes it private.
The proof of this step uses only totality and uniqueness of the source.

For example, take $B=\{0,1\}$ with $S_0=\{p,s\}$ and $S_1=\{q,s\}$
for distinct $p,q,s$. The shared output $s$ does no harm because $p,q$
still detect membership of $0,1$ respectively. If both rows are instead
$\{s\}$, distinct first rows $\{0\}$ and $\{1\}$ have equal composites.
A missing output can also lose information. If $S_0$ is empty, first rows
$\varnothing$ and $\{0\}$ both give empty composite rows.

## Comparison scope

The screen covered 314 saved comparisons across 71 series. B29 assumes
total maps and B54 compares partial maps after a partial injection.
B68 STOP classifies disagreement of defined values. B70 STOP constructs
a greatest inverse restriction. Neither obligation occurs here. B74
constructs row equivalence and tests complementary column restrictions.
This module imports only Base relations and subset.

| Local comparison 001 | Recorded value |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement SHA-256 | `77b6e0e0ecb5add0e55046128fcde8e1d144773fb69da0d36b9351d0b0b05557` |
| Module SHA-256 | `84ebddf8608c147db5a32230d4b5f3d5e617d2fcd7eedbad6c5f1672c78aedf9` |
| Locked offline metadata and verification | Both exited 0 with empty stderr. The sole verification returned `success=true`. |

All seven inputs stayed unchanged. The fixed six-atom guard was preserved.
Separate finite checks covered 305,169 ordered row pairs over 5,058
relations $S$ with $|B|=0,\ldots,3$ and $|C|=0,\ldots,4$. In 7,200
cases every middle point had a private output and some output was shared.

Local draft only. Independent review is pending. Prior STOPs and HOLD #474
remain in force. No proof replay, solver, full run, formal acceptance,
pin, signature, shared environment, Kernel or TCB change.
