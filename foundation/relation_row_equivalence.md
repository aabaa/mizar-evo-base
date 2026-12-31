# B74 · Row equivalence of a relation

Original Base draft for [Formal #39](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8246704544).
[Statement and proof](src/relation_row_equivalence.miz#L36)

## Statement

Given any $R\subseteq A\times B$, there exists $E\subseteq A\times A$
such that for all objects $x,y$,

$$
xEy \iff x\in A\ \land\ y\in A\ \land\ \forall z\,(xRz\iff yRz).
$$

This $E$ is an equivalence relation on all of $A$. For $U\subseteq B$
and $x,y\in A$, the exact test is

$$
xEy \iff
\bigl(\forall z\in U\ (xRz\iff yRz)\bigr)
\land
\bigl(\forall z\in B\setminus U\ (xRz\iff yRz)\bigr).
$$

The two guarded tests express row agreement after restricting the
columns to each part. The same $E$ works for every $U$.

## Derivation

[Separate pairs from the square](src/relation_row_equivalence.miz#L12)
by retaining a member $p$ when some $x,y$ satisfy $p=(x,y)$ and the
two membership tests agree for every $z$. The product bound excludes
nonpairs. Injectivity of ordered pairs identifies both coordinates in
the filter. Conversely, the coordinates of any matching pair in the
square witness the filter. This constructs $E$ directly without a set
of rows.

[Reflexivity](src/relation_row_equivalence.miz#L77) holds because each
test agrees with itself. Swapping the two tests gives symmetry. Chaining
two biconditionals at the same $z$ gives transitivity. In particular,
two empty rows agree at every column, and if $B$ is empty then
$E=A\times A$. A row may also have several outputs.

[Restricting](src/relation_row_equivalence.miz#L181) an agreement valid
at every column gives both tests. Conversely, take any object $z$.
In $B$, membership in $U$ selects which test to use. Outside $B$, the
[bound on both edges](src/relation_row_equivalence.miz#L166) makes both
tests false. Thus the rows agree everywhere.

For example, take $A=\{a,b,c,d\}$, $B=\{0,1\}$ and
$R=\{(a,0),(a,1),(b,0)\}$. With $U=\{0\}$, rows $a,b$ agree on
$U$ alone. Rows $b,c$ agree on its complement alone. Rows $c,d$ agree
on both parts and hence in $E$.

## Comparison scope

The screen covered 310 saved comparisons including B66, B68 and B70,
plus B71. B68 and B70 remain stopped. Earlier bounded pair constructions
for total maps use a related filter. ImageRowClass assumes a supplied
row relation. This draft constructs the relation for arbitrary $R$ and
proves the complementary column test. It imports only the Base modules
`relations` and `subset`. All four local definitions are private.

| Comparison 001 | Saved value |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Module SHA-256 | `88d6a8d9caa0c3039f31c1f741a5dbe9b7116399c0b9e266f0d239215564fb7e` |
| Statement SHA-256 | `0ba6b559255526cdf2c3c20bf224147a965145711d44bed957944cdcc8f79e66` |
| Locked offline metadata and verification | Both exited 0. The sole verification returned `success=true` with empty stderr. |

The seven input hashes stayed unchanged. The fixed six-atom limit
remained in force. Separate finite checks covered every relation and
column subset for carrier sizes zero through four, giving 74,963 relations
and 1,157,359 splits. These included 1,901 relations with at least two
empty rows and 73,684 with at least one multivalued row.

This is a local comparison only. Independent review remains pending.
No proof replay, solver, full run, formal acceptance, pin, signature,
Kernel or TCB change. The existing HOLD remains in effect.
