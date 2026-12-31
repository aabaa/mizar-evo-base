# Reflexive completion of a transitive relation

[ReflexiveCompletion](src/reflexive_completion.miz#L106) is an original
Base proof. Supply a set $A$, a relation $R\subseteq A\times A$ that is
transitive, and the identity $I$ on $A$. The [identity law](src/reflexive_completion.miz#L6)
says that an arbitrary object belongs to $I$ exactly when it is $(x,x)$
for some $x\in A$. No point, loop in $R$, totality or finiteness is assumed.

The [two set descriptions](src/reflexive_completion.miz#L19) give witnesses

$$
P=I\cup R,\qquad D=R\setminus I.
$$

Union is bounded by the two supplied sets. Deletion separates from $R$.
The witnesses specify membership for every object, excluding stray nonpairs.

## The least preorder

The [diagonal argument](src/reflexive_completion.miz#L134) uses ordered-pair
injectivity. If $Q$ contains every loop at a point of $A$, each member of
$I$ is such a loop, so $I\subseteq Q$. Taking $Q=A\times A$ gives the bound
for $I$ and hence for $P$. Every point has its loop in $P$.

For a [path](src/reflexive_completion.miz#L226) $xPyPz$, if $x=y$ the
second step gives $xPz$. If $y=z$ the first does. Otherwise both steps
belong to $R$, so transitivity yields $xRz$ and hence $xPz$.

Certainly $R\subseteq P$. For every reflexive $Q$ on $A$ the
[containment test](src/reflexive_completion.miz#L282) gives

$$
P\subseteq Q\quad\Longleftrightarrow\quad R\subseteq Q.
$$

Forward, restrict the inclusion to $R$. Backward, each member of $P$
belongs either to $I\subseteq Q$ or to $R\subseteq Q$. This applies in
particular to every preorder containing $R$. Thus $P$ is least, and any
other least preorder containing $R$ equals $P$ by mutual inclusion.

## Partial order and strict comparisons

For $x\ne y$, [completion preserves and reflects](src/reflexive_completion.miz#L327)
the edge $xRy$. Hence any two opposite edges between distinct points
survive completion and any such edges in $P$ were already in $R$.
Consequently $P$ is a partial order iff $R$ is antisymmetric.

[Deleting loops](src/reflexive_completion.miz#L395) gives, unconditionally,

$$
P\setminus I=D=\{(x,y)\in R:x\ne y\}.
$$

Here the square bound ensures that a diagonal edge of $R$ is a loop at a
point of $A$. The [strict part](src/reflexive_completion.miz#L424) uses
$xPy\land\neg yPx$. Such a pair is distinct and therefore belongs to $D$.
Conversely, under antisymmetry each edge of $D$ belongs to $P$ and cannot
have a reverse edge. If the strict part equals $D$, a distinct two-way
pair of $R$ would belong to $D$ in both directions, a contradiction.

[Transitivity of $D$](src/reflexive_completion.miz#L510) is also equivalent
to antisymmetry of $R$. A distinct two-way pair would force a deleted loop.
Conversely, two steps in $D$ compose in $R$. Equal outer points would force
equal first and middle points by antisymmetry, contradicting the first
step in $D$. Thus the composite survives deletion.

## Which loops can be replaced?

For every $S\subseteq I$ the [third witness](src/reflexive_completion.miz#L604)
is $T=S\cup D$. It lies in $A\times A$, satisfies $I\cup T=P$ and
$T\setminus I=D$, and obeys the exact criterion

$$
T\text{ transitive}\quad\Longleftrightarrow\quad
\forall x,y\ (xRy\land yRx\land x\ne y\ \Rightarrow\ (x,x)\in S).
$$

[Necessity](src/reflexive_completion.miz#L714) follows by composing the
two surviving edges. Exchanging $x,y$ forces the loop at the other end too.
For [sufficiency](src/reflexive_completion.miz#L766), a loop step contracts
the path. Two proper steps compose in $R$. With distinct outer points
the composite lies in $D$, and with equal outer points the criterion
puts the required loop in $S$.

### Boundaries

* On the empty carrier all three witnesses are empty. On a singleton,
  $P=I$ and $D$ is empty for either possible $R$.
* If $R$ is empty then $P=I$. If $R$ is already reflexive then $P=R$.
  An isolated point acquires only its loop.
* For $A=\{a,b,c\}$ with $a,b,c$ distinct and $R=\{a,b\}^2$, the
  asymmetric part of $P$ is empty, but $D$ contains both $(a,b)$ and
  $(b,a)$. The loops at $a,b$ are forced. The loop at $c$ is optional.
* Without transitivity, $R=\{(a,b),(b,c)\}$ on those three points still
  lacks $(a,c)$ after completion.

## Saved comparison and audit

The sole locked, offline comparison used processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` with executable SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
It exited 0 with empty stderr. Raw stdout follows.

```json
{"command":"verify","error":null,"kind":"command_finished","schema_version":1,"success":true}
```

The seven SHA-256 digests matched before and after. The six support
files match Base `966bd357269e7e20ad62211fa444f634ef034749` and both
original B143 and B144 packages. Only the new root and its two imported
leaves enter the Mizar source closure.

```text
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
a25d26ff497cb3326a345bc39face989236373955fcc98b69489684ef8b30d8b  foundation/src/reflexive_completion.miz
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
```

The static review covers 147 justifications. Ten reach a conservative
bound of six atoms. The command gives no runtime atom trace or separate
proof certificate. An independent finite model enumerated all relations
on each labelled carrier of size zero through four. It checked all 4,181
transitive inputs, 16,370,423 comparisons with reflexive targets and
65,329 choices of loops. It also computed each least extension independently
as the intersection of its preorder supersets. These finite checks
supplement the general proof. Formal admission remains pending.
