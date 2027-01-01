# N8 · Common outputs and pointwise closure

[CommonAttributeClosure](src/attribute_closure.miz#L74) passed one isolated
comparison. Independent review and formal admission remain pending.

## Closing an input without forming a set

Take any sets $R,U$. Write $xRy$ for `ordered_pair(x,y) in R`. Here $U$
is the input. All point and output variables range over **all objects**.
The [four predicates](src/attribute_closure.miz#L5) are

$$
\begin{aligned}
F_U(y) &\iff \forall u\,(u\in U\Rightarrow uRy),\\
P_U(x) &\iff \forall y\,(F_U(y)\Rightarrow xRy),\\
H_U(y) &\iff \forall z\,(P_U(z)\Rightarrow zRy),\\
P_U^{(2)}(x) &\iff \forall y\,(H_U(y)\Rightarrow xRy).
\end{aligned}
$$

The second application substitutes a formula for membership. Neither
application requires a set of common outputs or a set of closure points.

* **Extensive.** If $x\in U$, apply each $F_U(y)$ at $x$.
* **Monotone.** If $U\subseteq V$, then $F_V(y)$ implies $F_U(y)$.
  Hence $P_U(x)$ implies $P_V(x)$.
* **Idempotent.** [Stability of common outputs](src/attribute_closure.miz#L150)
  gives $H_U(y)\iff F_U(y)$. For the forward direction every input passes
  $P_U$. For the reverse direction each passing point has the edge to $y$
  by definition. Thus $P_U^{(2)}(x)\iff P_U(x)$.

For $U=\varnothing$, every object is a common output, so passing requires
an edge to every object. Restricting outputs to the observed range would
change that test. At the opposite extreme, if no output is common then
every object passes. The theorem assumes no universal set.

## Which replacements preserve the common outputs?

For **any** set $V$, even one incomparable with $U$, the
[replacement criterion](src/attribute_closure.miz#L283) is

$$
\begin{aligned}
&\forall y\,(F_U(y)\iff F_V(y))\\
&\quad\iff (\forall v\,(v\in V\Rightarrow P_U(v)))\ \land
  (\forall y\,(\neg F_U(y)\Rightarrow
    \exists v\,(v\in V\land\neg vRy))).
\end{aligned}
$$

The first condition prevents losses. Every old common output must
occur at every replacement point. The second prevents gains. Each
previously noncommon output needs a missing edge in $V$, and the
witness may depend on the output. Conversely, equality gives the
first condition directly and the second by negating the universal
test on $V$. This argument needs no complement relation.

For example, take rows $a,b,c$ with outputs $\{p,q\},\{p,r\},\{p\}$
respectively, with distinct $p,q,r$. For $U=\{a,b\}$ the only common
output is $p$. Replacing $U$ by $\{a\}$ keeps a passing point but gains
$q$. Replacing it by $\{c\}$ preserves exactly the common outputs,
although the two inputs are disjoint.

Now suppose a set $C$ is [separately supplied](src/attribute_closure.miz#L372)
with $\forall x\,(x\in C\iff P_U(x))$. Extensivity gives $U\subseteq C$.
Every member passes, and every missing edge witnessed in $U$ still has
a witness in $C$. Thus $C$ has exactly the same common outputs. Every
other set with those outputs satisfies the first condition and lies in
$C$. This proves **greatest** by inclusion, hence maximal. For a fixed
ambient input carrier $A$ containing $U$, the same reasoning works
with the supplied membership test $x\in A\land P_U(x)$ and competitors
$V\subseteq A$. This bounded observation is a mathematical corollary.

## Prior work and scope

On fixed input and output carriers the construction is classical double
derivation in formal concept analysis. Its closed extents correspond
to formal concepts. The theorem builds no concept lattice. The local
screen covered 831 statement records under 653 names and 179 legacy
extracts. It found no identical combined statement. This is a partial
comparison and makes no claim of mathematical priority or MML credit.

| Earlier result | Overlap and distinction |
| --- | --- |
| B125 STOP and B126–128 notes | B125 proposed two bounded set constructors and a product correspondence. B126 already explains the bounded closure laws. N8 iterates the predicate itself and tests arbitrary replacements without either representative. |
| B127 notes and N7 STOP | Maximal rectangles compare two supplied sides. N7 assumes both inhabited. Here the input can be empty and nonmaximal. Competitors need no supplied second side. |
| N2–3 | Two inputs determine a greatest output factor. N8 varies the entire input while keeping **all** common-output tests fixed. |
| `ClosureGeneratorOrder`, `LeastAboveClosure` | These start with a supplied order and graph. Here the closure laws follow directly from membership and edges. |
| `ImagePreimageClosure`, `RestrictedRangeMatching` | On bounded carriers one can express failures as hits in a complement relation. The image result uses representative sets. N8 needs neither those sets nor a graph of all missing edges. |

## Comparison record

The sole root imports the existing [relations](src/relations.miz)
and [subset](src/subset.miz) modules. Both are used. This avoids the
disconnected subset source in N9. A static check of the 81 justifications
counted at most six atoms per step, counting quantified occurrences
separately. The explicit witness is a member missing an edge.

The prebuilt processor ran `mizar verify --locked --offline --message-format json`
once. Exit was 0, JSON reported success and stderr was empty. All seven
input digests and the executable digest matched before and after.

| Item | Identity |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Module SHA-256 | `7679ed3e8c97f197906f505ef4a1bfac6032066baf06f1ce5cc4c03c84c426d5` |

A separate finite check ranged over input and output carrier sizes
0 through 4 with product at most 12. All 9,427 tables, 108,783 inputs
and 1,423,633 replacement cases passed. Of the 536,335 replacements
preserving all common outputs, 171,830 were incomparable with the
original input. These finite tests use bounded domains.
