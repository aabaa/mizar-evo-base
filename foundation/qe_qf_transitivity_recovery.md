# Q-E and Q-F · Recovering transitivity by restriction

[TransitivityRecovery](src/transitivity_recovery.miz#L199) is an original
Base candidate. Its sole isolated verification passed. Independent review
and admission remain pending.

Let $m\in T\subseteq S$. For a supplied set $R$ write $xRb$ for
`ordered_pair(x,b) in R`. Only outputs in the supplied set $B$ count.
Write $H(x,y)$ if some $b\in B$ satisfies $xRb$ and $yRb$. For a region
$U$ containing $m$, the proof uses three [point tests](src/transitivity_recovery.miz#L25).

* $P(U)$ means that for all $x,y\in U$, $H(x,m)\land H(m,y)$ implies $H(x,y)$.
* $L_U(b)$ means that $b\in B$, $mRb$ and some $x\in U$ different from $m$
  satisfies $xRb$. Call such an $x$ a partner on $b$.
* $N(U)$ means that any two outputs satisfying $L_U$ are equal.

Q gives at most one common output to distinct inputs. The theorem needs
only [Q at the center](src/transitivity_recovery.miz#L56), for $m$ and
each $x\in S$ different from $m$. Thus ordinary Q on any ambient carrier
containing $S$ suffices. [Local exclusion on $U$](src/transitivity_recovery.miz#L72)
forbids the six edges along $m,b,x,d,y,c,m$ with $m,x,y\in U$ pairwise
distinct and $b,c,d\in B$ pairwise distinct. Extra edges are allowed.
Inputs and outputs may overlap.

## Q-E · Which restrictions work?

[Inheritance](src/transitivity_recovery.miz#L217) holds without Q or
exclusion. Every path tested on $T$ was tested on $S$, and the closing
link depends only on $R,B$ and the endpoints. Hence $P(S)\Rightarrow P(T)$.

Say that $T$ clears $b$ when every partner on $b$ in $S$ lies outside
$T$. This is a universal test on points. [Witness transfer](src/transitivity_recovery.miz#L273)
and the [pair test](src/transitivity_recovery.miz#L325) give two more
unconditional laws.

1. $L_T(b)$ holds iff $L_S(b)$ holds and $T$ does not clear $b$.
2. $N(T)$ holds iff for every two distinct outputs shared at $m$ in $S$,
   $T$ clears at least one of them.

Indeed, a surviving partner witnesses both the old sharing and failure
to clear. Conversely, if no partner remains, every original partner was
omitted. Applying this observation to two outputs gives the second law.

**Under Q at $m$ on $S$ and exclusion on $T$, $P(T)\iff N(T)$.**
Thus, if $P(S)$ failed, the pair test decides exactly when restriction
repairs it. No exclusion on the omitted part of $S$ is needed here.

For the [local implication](src/transitivity_recovery.miz#L452), take two
partners $x,y$ with outputs $b,c$. If $x=y$, Q gives $b=c$. Otherwise
transitivity supplies an output $d$ joining $x,y$. Exclusion forces a
repetition. If $d=b$ then $m,y$ share $b,c$, and if $d=c$ then $m,x$
share $b,c$. Q gives equality in either case. [Conversely](src/transitivity_recovery.miz#L627),
a path with one endpoint equal to $m$ already gives the desired link.
For two other endpoints both witnesses count for $N(T)$ and so coincide.

An **empty center row** has no incident path and no diagonal link.
A nonempty **private row** has a diagonal link but no other partner.
Both satisfy $P(T)$ and $N(T)$. Arbitrarily many private outputs may
coexist with a single shared output. No row coverage or reflexivity
assumption is used.

## Q-F · Deleting one point

Assume $a\in S$ and for every $x\in S$, $x\in T\iff x\ne a$.
Since $m\in T\subseteq S$, [substitution gives $m\ne a$](src/transitivity_recovery.miz#L759).
For each originally shared output, [clearing it](src/transitivity_recovery.miz#L767)
is equivalent to $a$ being its sole partner. Existence follows from
original sharing. Every missing partner must equal $a$.

Now impose Q at $m$ and local exclusion **on $S$**. The latter
[descends to $T$](src/transitivity_recovery.miz#L852). Then

$$
\neg P(S)\land P(T)
\quad\Longleftrightarrow\quad
\begin{gathered}
\text{exactly two distinct outputs are shared at }m\text{ in }S,\\
\text{and one has }a\text{ as its sole partner.}
\end{gathered}
$$

* [Necessity](src/transitivity_recovery.miz#L938). Failure gives two
  distinct originally shared outputs. Recovery clears at least one.
  [At most one can be cleared](src/transitivity_recovery.miz#L889),
  since $m,a$ would otherwise share two outputs. Name the cleared one
  $b$ and the survivor $c$. Every originally shared $d$ either was
  cleared, hence equals $b$, or survived, hence equals $c$.
* [Sufficiency](src/transitivity_recovery.miz#L1082). Two distinct
  shared outputs force failure on $S$. Deleting the sole partner of $b$
  clears it. Every survivor equals $c$, so $P(T)$ holds. In particular
  a successful deletion proves $H(m,a)$ even without assuming adjacency.

For example, give $m$ the outputs $b,c,p$ and give $a$ only $b$.
Give two further inputs $x,y$ only $c$ each. Deleting $a$
repairs transitivity. Deleting just $x$ leaves $y$ on $c$ and fails.
The private output $p$ never counts.

### Why the assumptions matter

Each row below lists outputs in $B$. Delete $a$ and keep every other input.

| Rows at $m,a,x,y$ in order | What fails |
| --- | --- |
| $\{b,c,d\},\{b,c\},\{d\},\varnothing$ | Without Q at $m,a$, deletion clears two outputs and repairs a row with three originally shared outputs. |
| $\{b,c\},\{b\},\{b,d\},\{c,d\}$ | Without exclusion on $T$, deletion repairs the broken path $a,m,y$ while both original outputs remain shared. The surviving triangle closes through $d$. |
| $\{b,c\},\{b,d\},\{c,d\},\varnothing$ | With exclusion only on $T$, the two-output and sole-partner test holds but $P(S)$ already held. |

## Scope and evidence

[Base #153, SharingTransitivity](https://github.com/aabaa/mizar-evo-base/blob/723f98a8cb4e48d411ea01c367ea731a2eb107c1/foundation/src/sharing_transitivity.miz#L113-L119)
already includes the single-region shared-output criterion, cross-column
failure and a covered-row specialization. The local argument here supplies
that criterion internally. Q-C (`NeighborColumns`) classifies sharing
among neighbors. In the example with the private output $p$, the neighbors
form two classes before deleting $a$ and one afterwards. The new statements compare regions,
track every cleared column and characterize exactly which one-point
deletions repair a failure. No earlier proof was imported or replayed.
Q-A/B remains stopped.

The frozen workspace contained `Cargo.toml`, `Cargo.lock`,
`foundation/Cargo.toml` and four files under `foundation/src` —
`lib.rs`, `relations.miz`, `subset.miz` and `transitivity_recovery.miz`.
The first six matched Base. All seven inputs and
the executable retained their hashes. Static analysis counted 203
justifications, 28 at six atoms. The single `mizar verify --locked
--offline --message-format json` invocation returned exit 0, JSON
success and empty stderr. No set constructor, axiom, dependency,
Kernel, TCB or pin change.

| Identity | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| New root | `a88096a908beeee49300510325630a0075fe15d131df5f681960562dab9869c5` |
| Raw stdout | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

A separate finite check enumerated 74,963 relations with both carrier
sizes from zero through four and 7,678,204 choices of $S,T,m$.
The Q-E hypotheses held in 4,746,814 cases, including 514,946 empty
center rows and 2,354,492 nonempty private-only rows in $T$.
Of 2,027,506 eligible single deletions, 100,644 repaired a failure.
In 5,640 repairs the surviving output had multiple partners.
All comparisons passed.
