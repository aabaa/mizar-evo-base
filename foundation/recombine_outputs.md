# N4M02 · When two repaired output domains fail together

[RecombineOutputs](src/recombine_outputs.miz#L106-L116) · [Owner request, item 2](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8291936260) · [Base #202 at 052b41a](https://github.com/aabaa/mizar-evo-base/blob/052b41a5e5d17b0df4e35ec23b0f771d1c24b5bf/foundation/src/output_restriction.miz#L94-L103)

**The union fails exactly when the same pair of rows has a common output on one side and a distinguishing output on the other.** Either side can supply the common output. The sole comparison passed. Independent review of this draft is pending.

## Statement

Keep the [data and row law of #202](src/recombine_outputs.miz#L6-L49).
The supplied relations satisfy $R\subseteq A\times B$, $S\subseteq B\times C$,
$T\subseteq A\times C$. The graph $S$ is total and single-valued on $B$.
For all objects $x,c$,

$$xTc \iff \exists b\in B\;(xRb\land bSc).$$

Each pair of $R$ rows agrees on $B$ or is disjoint there.
For each of $D,E\subseteq C$, the rows of $T$ obey the same law on that domain.
The supplied $U$ has exactly the members of $D\cup E$.
All restrictions test the same image. The domains may overlap and may omit outputs.

Fix $x,z\in A$. Write $I=T_x\cap T_z$ for the common outputs and
$G=T_x\triangle T_z$ for those on exactly one row.
These are pointwise tests. Either row can own a distinguishing output.
The pair violates the law on $U$ iff one of the following holds.

| Common output | Distinguishing output | Necessary locations of all such witnesses |
|---|---|---|
| $I\cap D\ne\varnothing$ | $G\cap E\ne\varnothing$ | $I\cap E=\varnothing$ and $G\cap D=\varnothing$ |
| $I\cap E\ne\varnothing$ | $G\cap D\ne\varnothing$ | $I\cap D=\varnothing$ and $G\cap E=\varnothing$ |

In either case $(T_x\cup T_z)\cap D\cap E=\varnothing$ and
$R_x\cap R_z=\varnothing$, with $R_x\ne R_z$.
The entire law fails iff such a pair exists.

## Proof and dependency map

Common outputs on $U$ come from $D$ or $E$. Agreement on $U$ requires
agreement on both. A side containing a common output forces agreement,
so every distinguishing witness must lie outside it. The other side has
a distinguishing output and must have disjoint rows. On the intersection
the rows agree and cannot both contain the point, so neither contains it.
Conversely the two witnesses survive on $U$ and refute both branches of
the law. If the source rows agreed, switching rows in an image path
would preserve its middle witness in either direction. Exactness would
give agreement on $U$, contradicting the distinguishing output.
The source law therefore gives disjointness. No injectivity is used.

The seven-input scope permits only the two shared imports. The proof
rederives the needed parts of [OutputRestriction](https://github.com/aabaa/mizar-evo-base/blob/052b41a5e5d17b0df4e35ec23b0f771d1c24b5bf/foundation/src/output_restriction.miz)
locally. The following references use that exact revision.

| #202 lines | Use in this proof |
|---|---|
| 3–65, 79–85, 95 | [Unchanged predicates](src/recombine_outputs.miz#L3-L72) and [source premises](src/recombine_outputs.miz#L106-L124). Totality and uniqueness retain the original scope. |
| 111–163, 220–247 | [Exact through Match](src/recombine_outputs.miz#L127-L179) feed [Disjoint on U](src/recombine_outputs.miz#L238-L265). [Pairs](src/recombine_outputs.miz#L454-L465) applies the result to the violating keys. |
| 166–217 | [Unequal and Difference](src/recombine_outputs.miz#L182-L235) generalize the cut to any $W$. [Criterion](src/recombine_outputs.miz#L425-L453) uses both directions on $D,E$ and [Positions](src/recombine_outputs.miz#L490-L517) uses Unequal on each. |
| 250–291 | [Meet, Lift and Common](src/recombine_outputs.miz#L268-L360) transfer a common witness to $U$ and split it back. [Equal](src/recombine_outputs.miz#L362-L409) restricts and recombines agreement. |
| 294–311, 314–386 | [Local and Criterion](src/recombine_outputs.miz#L412-L453) use both restricted laws to exclude same-side witnesses. [Locate](src/recombine_outputs.miz#L468-L488) checks every column. [Complete and Obstruction](src/recombine_outputs.miz#L520-L585) bind the same two keys in the global equivalence. |

## Comparison record

Base `966bd357269e7e20ad62211fa444f634ef034749`, fixed processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` by saved provenance and binary hash.
Locked offline metadata and verification exited 0 with empty stderr.
Verification reported `success=true`. All seven input hashes stayed fixed.
The source audit counted 123 justifications, at most six atoms each,
and five explicit witness introductions. Counts are static.
A separate finite check covered 450,144 eligible configurations with
four middle points and three outputs, including 12,096 union failures.

Source SHA-256 `060424edda64246dfc25720d48d697e754e06f1fceca1b42089fd2c76a5eb67e`.
The local archive `n4m02-recombine-outputs.tar.gz` preserves the screen,
dependency checks, frozen inputs and raw results for review without replay.
No formal admission, signature, pin change, trust change or merge.
