# Which classes must the boundary tests cover?

Let $E\subseteq F$ be equivalence relations on the same set $A$, and let
$D\subseteq A$ be supplied. Write $H_R(U)$ for the points of $A$ whose
$R$-class meets $U$, $L_R(U)$ for those whose class lies in $U$, and
$\partial_R U=H_R(U)\setminus L_R(U)$. The input at $d$ is always
$C_d=H_E(\{d\})=[d]_E$, including on the $F$ side.

[CoarseBoundaryTestDomain](src/coarse_boundary_test_domain.miz#L69)
proves the following equivalence separately at each $d\in D$ and for the
whole family of tests.

$$
\partial_E C_d=\partial_F C_d
\quad\Longleftrightarrow\quad
[d]_E=[d]_F.
$$

If all tests pass, then

$$
F\setminus E\ \subseteq\
(A\setminus H_E(D))\times(A\setminus H_E(D)).
$$

Thus **both** endpoint classes of each new pair miss $D$. If $D$ meets
every $E$-class, $H_E(D)=A$ and the restricted tests give $E=F$.
The tests need no choice of representatives and may repeat a class.

## Why the restriction matters

[Base #222](https://github.com/aabaa/mizar-evo-base/blob/5ce2cff73c2822130680453441918b08d3a648d4/foundation/src/coarsened_equivalence_boundary.miz#L44-L57)
characterizes $E=F$ by agreement on **every** $U\subseteq A$. Here only
the classes indexed by $D$ are tested. For example, let $E$ have blocks
$\{a,b\},\{c\},\{d\}$ and let $F$ merge just the last two. With
$D=\{a\}$ the sole test passes, although $E\ne F$. Adding $c$ detects
the merge because $\partial_F\{c\}=\{c,d\}$ and $\partial_E\{c\}=\varnothing$.
When $D=\varnothing$ the tests are vacuous. On the empty ground they
also cover every class.

## Proof and dependence on #222

This original Base result uses the common square bound, reflexivity,
symmetry, transitivity and inclusion from #222. The module retains its
four bounded definitions and derives the needed inferences locally.

1. The [singleton computation](src/coarse_boundary_test_domain.miz#L138)
   follows [#222, lines 315–321](https://github.com/aabaa/mizar-evo-base/blob/5ce2cff73c2822130680453441918b08d3a648d4/foundation/src/coarsened_equivalence_boundary.miz#L315-L321).
   Membership means $x\in A$ and $xRd$. A hit $xRu$ with $uRd$ implies
   $xRd$. Every neighbor $v$ of $x$ then satisfies $vRxRd$. Hence a
   [class has empty boundary](src/coarse_boundary_test_domain.miz#L148)
   for its own relation. This gives the reverse implication when the two
   classes coincide.
2. For the forward implication, specialize the
   [inside and outside argument of #222](https://github.com/aabaa/mizar-evo-base/blob/5ce2cff73c2822130680453441918b08d3a648d4/foundation/src/coarsened_equivalence_boundary.miz#L381-L486)
   to a [selected center](src/coarse_boundary_test_domain.miz#L261).
   The loop at $d$ witnesses $d\in H_F(C_d)$. Agreement rules out a new
   boundary point there, so $d\in L_F(C_d)$. By symmetry every member
   of $[d]_F$ lies in $C_d$. Inclusion gives the other containment.
3. Suppose $xFy$ and $xEd$ for some $d\in D$. Then $yFxFd$, so the
   [test at that same point](src/coarse_boundary_test_domain.miz#L523)
   gives $yEd$ and hence $xEy$. Reversing the pair proves the
   [second endpoint restriction](src/coarse_boundary_test_domain.miz#L603).
   With coverage, [recovery](src/coarse_boundary_test_domain.miz#L627)
   uses the [product argument of #222](https://github.com/aabaa/mizar-evo-base/blob/5ce2cff73c2822130680453441918b08d3a648d4/foundation/src/coarsened_equivalence_boundary.miz#L493-L525)
   to pass from ordered pairs to every member of $F$ and conclude by
   extensionality.
