# B52 · Closure from supplied least elements

[LeastAboveClosure](src/least_above_closure.miz#L34) is an original Base
comparison result. The single locked, offline comparison passed. Admission
and separate reviewer sign-off remain pending.

## Statement

Let $R$ be a partial order on $D$, let $F \subseteq D$, and supply a
total relation $C \subseteq D \times D$. For **every** edge $(x,u)$ require

$$
u \in F, \qquad x \le u, \qquad
\forall y \in F\; (x \le y \implies u \le y).
$$

Then $C$ is the graph of a single-valued, extensive, monotone, idempotent
map $c$ on $D$, and $\mathrm{Fix}(c)=F$. Each $x$ has an explicit output
$u$ with both $(x,u)$ and $(u,u)$ in $C$. The empty carrier is allowed.
Existence of the total relation is a hypothesis.

## Argument

1. [Uniqueness](src/least_above_closure.miz#L114). If a row has values
   $u,v$, each qualifies as a competitor for the other. Thus $u \le v$
   and $v \le u$, so $u=v$. Extensivity is part of the least-element test.
2. [Monotonicity](src/least_above_closure.miz#L151). For $x \le y$,
   transitivity gives $x \le y \le c(y)$. Since $c(y) \in F$, leastness
   at $x$ gives $c(x) \le c(y)$.
3. [Exact fixed set](src/least_above_closure.miz#L181). For $y \in F$,
   totality supplies a value at $y$. Reflexivity makes $y$ a competitor,
   so $c(y) \le y$. Extensivity and antisymmetry give $c(y)=y$.
   Conversely every loop lands in $F$.
4. [Idempotence](src/least_above_closure.miz#L245). Every output belongs
   to $F$, so it has a loop. The [witness](src/least_above_closure.miz#L285)
   is the same output $u$ supplied by the row at $x$.

Leastness matters. On the poset with $0<a$ and $0<b$ and incomparable
$a,b$, put $F=\{a,b\}$. Choosing $a$ at $0$ and fixing $a,b$ gives a
minimal eligible value at each input. Monotonicity fails at $0 \le b$.

## Scope

[Draft #93](https://github.com/aabaa/mizar-evo-base/pull/93)
already proves that the output of a closure is the least fixed point
above its input. [Draft #95](https://github.com/aabaa/mizar-evo-base/pull/95)
already compares closures by reverse inclusion of fixed sets. With
the converse above, $F \subseteq G \iff c_G \le c_F$ follows directly
from #95. Neither result was submitted again. #95's composite argument
starts with two commuting closures. Here $F$ is arbitrary and no closure
is assumed. B58's stopped comparison concerns intersections of relative
closed extensions. It supplies no dependency.

## Saved comparison 001

| Record | Value |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement SHA-256 | `4ad965155a8d4ee5dfc3e454d79ec1ca5c3bac596619b5511a13baa3bfc72d3b` |
| Module SHA-256 | `d18fcb50b409d09b9fa64ebba341d837b8290c712f5abad6fb700d96d674a052` |
| Locked/offline metadata and verification | Both exited 0 with empty stderr |

The isolated package contained the two manifests, lockfile, lib.rs,
relations.miz, subset.miz and this module. All three private predicates
are local and expanded in the public statement. The six-atom limit
was unchanged. No earlier theorem was replayed. No adjunction, set of
all functions, installation, shared environment, Kernel, TCB or pin
change was used.

Two finite enumerations agreed on all 1,014 qualifying triples
$(R,F,C)$ over 243 labeled posets of sizes zero through four, including
3,987 input witnesses. These are supplementary checks only.
