# B78 · When restriction preserves closure values

[ClosureLocality](src/closure_locality.miz#L65) is an original Base draft
for [Formal #39, B78](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8246704544).
Its first and only isolated comparison passed.

## The closedness test

Let $c$ be a closure on the subsets of $A$ and $U\subseteq A$. Write
$c_U(X)=U\cap c(X)$ for $X\subseteq U$. Then

$$
c(U)=U\quad\Longleftrightarrow\quad
\forall X\subseteq U,\quad c_U(X)=c(X).
$$

If $U$ is closed, [monotonicity](src/closure_locality.miz#L116) gives
$c(X)\subseteq c(U)=U$ for every such $X$, so the intersection leaves
the output unchanged. Conversely, [test $X=U$](src/closure_locality.miz#L184).
The hypothesis gives $U\cap c(U)=c(U)$ and extensivity gives
$U\cap c(U)=U$. This also handles $U=\varnothing$.

The graph $C$ in the statement is total and single-valued on subsets
of $A$. Every output contains its input and has a loop, and the rows
respect inclusion. Thus $H$ in the [criterion](src/closure_locality.miz#L154)
is exactly $c(U)$. No extra existence assumption is needed.

## Agreement on a supplied cover

Let $c,d$ be closures on the same universe and let $P$ cover $A$.
[Agreement on each part](src/closure_locality.miz#L237) means
$c(X)=d(X)$ for each $S\in P$ and every $X\subseteq S$. Equivalently,

$$
\forall X\subseteq A,\qquad
(\exists S\in P,\ X\subseteq S)\ \Longrightarrow\ c(X)=d(X).
$$

Use the witnessing part for the forward implication. Conversely, given
$S\in P$ and $X\subseteq S$, [take that same $S$](src/closure_locality.miz#L293)
as witness. Coverage supplies a part for each point. The implication
requires one part containing the whole input. It leaves agreement
elsewhere undecided.

If the available comparison is only $c_S(X)=d_S(X)$, a sufficient
condition for recovering the ambient equality is that each part be
closed for both operators. [Apply the closedness test twice](src/closure_locality.miz#L315)
to get $c(X)=c_S(X)=d_S(X)=d(X)$.

## Two limits on the conclusion

* **Unions.** Cover $\{a,b,p\}$ by its singletons. Let $c$ be the
  identity and let $d(X)$ add $p$ exactly when $\{a,b\}\subseteq X$.
  The trigger is monotone and adding $p$ leaves it unchanged, so $d$
  is extensive, monotone and idempotent. Every part is closed under
  both operators and they agree on every subset of each part. On the
  union $\{a,b\}$, only $d$ adds $p$.
* **Equality after cutting.** Cover $\{a,b\}$ by its singletons.
  Keep $c$ the identity and let $d(X)$ add $b$ whenever $a\in X$.
  Again this defines a closure. Both restrictions to each singleton
  are the identity, yet $d(\{a\})=\{a,b\}$. Here $\{a\}$ is not
  $d$-closed.

These counterexamples are mathematical and finite checks. The machine
comparison covers the positive statements above.

## Scope and evidence

The screen covered 315 saved comparisons in 72 series. [#116](https://github.com/aabaa/mizar-evo-base/pull/116)
constructs the restriction and characterizes its fixed inputs. B78 tests
preservation of every ambient output. B45 compares least extensions.
B58 STOP concerns their intersections and remains closed. No prior
proof was replayed.

Finite controls checked 40,201 closure and subset cases on carriers
of size zero through four, plus 811,678 ordered pairs of closures with
covers on carriers of size zero through three. Among the latter, 544
cases had common closed parts and equal restrictions with some ambient
disagreement outside the stated scope.

| Comparison 001 | Record |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement SHA-256 | `7c473a1aa41884119afe61569c085ec1219a8354ac626e2bc1e09f2613a7f4bf` |
| Module SHA-256 | `01432a138a0cbdb06b9ee8114e8b10c07ee1926701b90b471b3337542b6eca98` |
| Locked offline metadata and verification | Both exited 0 with empty stderr. Verification returned `success=true`. |

All seven inputs stayed byte-identical. The run used separate private
targets and caches and the unchanged six-atom limit. Local comparison
only, pending independent review. No pin, admission, signature, Kernel
or TCB change.
