# N13M07 · Which switches realize a third normalization?

[TwoChoiceRegion](src/two_choice_region.miz#L188-L263) is an original Base
result for [Formal #39, N13M07](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8305189039).
The sole comparison passed. Independent review is pending.

Let $F:A\to B$ be total. Let $E,D,H:A\to A$ be total maps, each
preserving $F$ and constant on each $F$-fibre. For $U\subseteq A$,
use $T_U(x)=E(x)$ on $U$ and $T_U(x)=D(x)$ elsewhere in $A$. Put

$$
L=\{x\in A:H(x)\ne D(x)\},\qquad
R=\{x\in A:H(x)=E(x)\}.
$$

**All solutions are given by** $T_U=H\iff L\subseteq U\subseteq R$.
A solution exists exactly when $H(x)\in\{E(x),D(x)\}$ for every
$x\in A$. Indeed, where $D$ misses $H$ one must use $E$, and one
can use $E$ only where it matches $H$. The pointwise condition is
precisely $L\subseteq R$. When it holds, $L$ and $R$ themselves
are the least and greatest solutions.

Both bounds are unions of whole $F$-fibres, even if there is no solution.
With a solution, the free points are exactly

$$
R\setminus L=\{x\in A:E(x)=H(x)=D(x)\}=\{x\in A:E(x)=D(x)\}.
$$

Hence the solution is unique exactly when $E$ and $D$ agree nowhere.
This includes the empty domain, where the only choice is the empty set.
If $E=D\ne H$ on a fibre, that fibre lies in $L\setminus R$ and
prevents any solution. No majority representative is used.

For example, let the fibres be $\{0,1\}$, $\{2,3\}$ and $\{4,5\}$.
Choose constant values $(E,D,H)$ of $(0,1,0)$, $(2,3,3)$ and $(4,4,4)$
respectively. Then $L=\{0,1\}$ and $R=\{0,1,4,5\}$. All four choices
of membership for 4 and 5 work. The solution $\{0,1,4\}$ splits a fibre.

## Source conditions and proof

The published modules, saved comparison inputs and Git objects for
[#285](https://github.com/aabaa/mizar-evo-base/blob/dc100f0e4fbecb92157630bf52ce3bf63d1b889c/foundation/src/triple_normalization_agreement.miz#L132-L223)
and [#226](https://github.com/aabaa/mizar-evo-base/blob/e1ead1bba1fc784fb4a44b41f906eded5e74dc50/foundation/src/common_normal_form_region.miz#L149-L190)
match byte for byte. Only `.relations` and `.subset` are imported.
The proof rederives the required prior results locally.

| Prior lines | Local derivation and use |
| --- | --- |
| #285 3–40, 49–82, 89–114, 133–165 | [Graph definitions](src/two_choice_region.miz#L3-L100) and [hypotheses](src/two_choice_region.miz#L189-L221). Each edge of a normalizer connects inputs with a common $F$-value. Equal $F$-values imply identical output rows. Preservation alone would not imply constancy. |
| #226 98–104, 114–119, 128–132, 143–147, 956–1105 | [Carry and Saturation](src/two_choice_region.miz#L434-L519) transfer a shared output between two inputs of a fibre in either direction. [Result](src/two_choice_region.miz#L1241-L1264) applies this to $D,H$ and $E,H$. [Stable](src/two_choice_region.miz#L730-L832) complements the first agreement within $A$ and retains the second. |
| #285 225–390 | [Match through Intersections](src/two_choice_region.miz#L266-L431) use functionality of the shared graph to turn two agreeing pairs into a triple. [Result](src/two_choice_region.miz#L1193-L1240) supplies functionality. [Freedom](src/two_choice_region.miz#L835-L894) combines the three intersections with coverage to identify the free points. |

In #226 lines 150–181 the two normalizers arise as composites $GF$ and
$KF$ with total return maps $G,K:B\to A$ and $FGF=F=FKF$ (there $K$
is named $H$). That proof derives constancy before proving saturation.
Here $H$ is the third endomap, as in #285. The exact hypothesis of
#226's saturation step is constancy of both maps on the same fibres.
It is supplied directly for each pair. No extension to unused values
of $B$ or invocation of the full composite theorem is required.

[SwitchDef](src/two_choice_region.miz#L129-L135) expresses equality at
each input by a common output of the selected graph and $H$. This is
equivalent to equality of values by totality and functionality. The
guard $U\in\{U\}$ in the existential formula holds for every set.
[Classify through Endpoints](src/two_choice_region.miz#L522-L727)
prove both inclusions, their converse and the coverage test.
[NoFreedom through Singleton](src/two_choice_region.miz#L897-L1057)
compare the endpoints under uniqueness. In reverse, absence of free
points gives $R\subseteq L$, so any two solutions have identical
members. [Consequences](src/two_choice_region.miz#L1059-L1146) uses
$L$ as the existence witness. [Result](src/two_choice_region.miz#L1265-L1293)
constructs both sets using the [bounded definitions](src/two_choice_region.miz#L101-L111).

## Comparison record

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| #285 module | `82436d94cae4ab600ae6a0d514ebbff615b73ab34f877c26f8c2741f673b559b` |
| #226 module | `93d07e0c38e9be7fb4f7e3460bd15508e415d2f0fbfa5cfba4daf7fbbee9f2c9` |
| Statement | `c30ff6c3520f28f2b3bce86669c3d3aebb4a442fb708c33e5ac205413c8f4111` |
| Module | `e6be9399d8379b5e88bbaa1047d61cb38ac57f797445d59251ef4cccc8d306ff` |

The single locked offline comparison returned exit 0, JSON success and
empty stderr. All seven inputs and the executable retained their hashes.
All 196 static justification estimates were at most six atoms. The
verifier reports no per-step counts. The six-atom limit stayed fixed.

The local screen covered 819 theorem names including stopped drafts.
A supplemental enumeration over labelled carriers of sizes zero through
four checked 136,329 switches across 8,999 instances. Of 5,379 feasible
instances, 1,365 had unique solutions. These checks carry no proof credit.

Comparison only. No replay, admission, coverage credit, merge or changes
to pins, signatures, Kernel, TCB, solver or shared environment.
