# B102 · Relative distribution of bounded composition

Let $G$ be an equivalence on $A$, $E\subseteq G$, and
$F\subseteq A\times A$. Apply $E$ first. Then
[EquivalenceRelativeDistribution](src/equivalence_relative_distribution.miz#L45) proves

$$
(E;F)\cap G = E;(F\cap G).
$$

There is no commutation hypothesis. Neither $E$ nor $F$ needs to be
an equivalence. The bound on $E$ follows from its inclusion in $G$.
The explicit bound on $F$ states the common carrier convention.
The [path definition](src/equivalence_relative_distribution.miz#L31)
already confines both endpoints and the middle point to $A$, so edges
outside that square cannot affect the calculation. The empty carrier
is allowed.

## The same witness works

Fix $xEm$ with $x,m\in A$. Then $xGm$ by inclusion. For each $z\in A$,

$$
xGz \iff mGz.
$$

Going forward, symmetry gives $mGx$, then transitivity gives $mGz$.
Going back, compose $xGm$ with $mGz$. This
[row agreement](src/equivalence_relative_distribution.miz#L71)
uses no reflexivity.

* From $xEmFz$ and $xGz$, keep $m$ and combine $mFz$ with $mGz$.
* From $xEm$ and $m(F\cap G)z$, keep $m$ for $E;F$ and recover $xGz$.

The [two witness steps](src/equivalence_relative_distribution.miz#L100)
give agreement on ordered pairs. Both sides lie in $A\times A$, so
[every member can be decoded](src/equivalence_relative_distribution.miz#L205)
as a pair. Extensionality gives equality of the sets.

## Sharpness

For arbitrary bounded $E,G$, row agreement along every $E$ edge is
also necessary for the identity to hold for **every** bounded $F$.
Take $F=\{(m,z)\}$ and inspect $(x,z)$ for a given $xEm$.
The left side tests $xGz$ and the right side tests $mGz$.

When $G$ is an equivalence, the uniform condition is therefore exactly
$E\subseteq G$. For necessity take $F$ equal to the diagonal on $A$.
The equation becomes $E\cap G=E$. For a single fixed $F$, inclusion
need not be necessary, as $F=\varnothing$ illustrates.

## When the product represents a join

Suppose additionally that $E,F$ are equivalences and $E;F=F;E$.
By the established commuting product criterion, $E;F$ is then an
equivalence. It contains both factors by reflexivity, and every
equivalence containing both contains the product by transitivity.
Thus $E;F$ represents their least upper bound. Conversely, a product
representing that bound must be symmetric, and its converse is $F;E$.

Under these extra assumptions the displayed identity also identifies
the least upper bound of $E$ and $F\cap G$. Their product is an
equivalence because it equals the intersection of two equivalences,
and the same containment argument applies. No second commutation
hypothesis is needed.

For a strict cut without commutation, use partitions $01|2|3$ for $E$,
$0|123$ for $F$ and $012|3$ for $G$ on $\{0,1,2,3\}$. The edge $(0,3)$
via $1$ is removed. The edge $(0,2)$ via $1$ survives, while $(2,0)$
is absent even before cutting. The equality holds and neither product
in the identity supplies an equivalence join in this example.

## Verification scope

The original Base proof imports only `.relations` and `.subset`.
It uses six unchanged B99 definitions locally and includes no B99
theorem. The join discussion and sharpness argument are explanatory.
The only new formal comparison is the displayed equality.

The single locked, offline verification passed on Base `966bd35` with
processor `b909a5f`. The pinned kernel has a six-atom propositional
limit and emits no per-step counts. Separate finite checks covered
all 315,717 admissible triples on labeled carriers of sizes zero through
three, including 291,402 noncommuting cases.
