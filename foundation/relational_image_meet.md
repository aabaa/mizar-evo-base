# W14 · Direct images of the same input

[RelationalImageMeet](src/relational_image_meet.miz#L41) is an original
Base result. Let $R,S \subseteq A\times B$ and write $R_y$ for the
column of inputs related to $y$ by $R$. Then

$$
\bigl(\forall U\subseteq A,\ (R\cap S)[U]=R[U]\cap S[U]\bigr)
\quad\Longleftrightarrow\quad
\bigl(\forall y\in B,\ R_y\subseteq S_y\ \lor\ S_y\subseteq R_y\bigr).
$$

The direction of inclusion may vary with $y$. Empty columns are allowed.

## Membership and proof

B110's `image_in(B,F,U)` has membership law $y\in B$ and
$\exists u\in U,\ (u,y)\in F$. Outside $B$ all three images omit $y$.
Inside $B$ the remaining test is B38 and B59's `selected_at(y,F,U)`.
B85's `column_included(y,y,R,S)` tests inclusion at the same output.
The [private predicates](src/relational_image_meet.miz#L5) abbreviate
these laws. The public statement expands them and uses only
[relations](src/relations.miz) and [subset](src/subset.miz).
No image or column constructor is required.

* **Sufficiency.** A witness in the meet works in each relation. If both
  images contain $y$, take the witness from the smaller column.
  [Column inclusion](src/relational_image_meet.miz#L71) keeps that input
  in $U$ and supplies the other edge.
* **Necessity.** Take $x\in R_y$ and $z\in S_y$. The product bounds put
  both in $A$. Test the [unordered pair](src/relational_image_meet.miz#L222)
  $U=\{x,z\}$. Each image contains $y$, so one of these two inputs
  must have both edges. Thus $x\in S_y$ or $z\in R_y$. If any
  $z\in S_y$ lies outside $R_y$, every $x\in R_y$ belongs to $S_y$.
  [Otherwise](src/relational_image_meet.miz#L352) $S_y\subseteq R_y$.

## Prior results and local comparison

The read-only screen covered 416 theorem names across the saved Base
groups, drafts, statement index and local Git objects. No duplicate name
or matching obligation was found. Earlier range results concern the
whole range. B39 varies two target sets for one relation. B85–87 study
residuals, B88–89 row inclusion and its reflection, and B91, B92 and B94 exact
composition, including a shared witness for two fixed solutions. B110,
B114 and B122 use bounded images in results about maps. No stopped
submission or W24 input was replayed.

One isolated `mizar verify --locked --offline --message-format json`
on Base `966bd357269e7e20ad62211fa444f634ef034749` with the fixed
six-atom processor `b909a5faba5cb31877c17e0d6f6359db3972eb55`
exited 0 with JSON success and empty stderr. The executable and all
seven inputs retained their SHA-256 digests. The new module's digest is
`4740dd30f958e55ad5cd59c07544db0c4f7c185d3f67e1f90c7f10ccc717a0d3`.
Formal admission remains pending.
