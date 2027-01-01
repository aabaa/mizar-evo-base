# N5M03 · Where two normal forms agree

[CommonNormalFormRegion](src/common_normal_form_region.miz#L149-L190)
is an original Base comparison for [Formal #39, item 3](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8293240391).
The sole offline comparison passed. Independent review is pending.

Let $F:A\to B$ and $G,H:B\to A$ be total maps with $FGF=F=FHF$.
Write $E=GF$ and $D=HF$, composing from right to left. For every $x\in A$,

$$
E(x)=D(x)\quad\iff\quad D(E(x))=E(x)\quad\iff\quad E(D(x))=D(x).
$$

The largest subset on which the two normal forms agree is

$$
R=\{x\in A:E(x)=D(x)\}
 = F^{-1}\!\left(F\!\left(\mathrm{Fix}(E)\cap\mathrm{Fix}(D)\right)\right).
$$

Each fibre lies entirely in $R$ or misses it. The theorem expresses
membership pointwise by a shared output. Totality and single-valuedness
make this equivalent to equality at the input. Thus every subset on
which the outputs agree lies in $R$.

For example, on $A=\{0,1,2,3\}$ and $B=\{0,1\}$ take $F=(0,0,1,1)$,
$G=(0,2)$ and $H=(0,3)$ in input order. Both maps select 0 on the
first fibre and select different points on the second. The only common
fixed point is 0, yet $R=\{0,1\}$. In particular 1 belongs to $R$
without being fixed.

## How the proof uses Base #214

The saved [NormalizationRepresentativeChange](https://github.com/aabaa/mizar-evo-base/blob/0215499bb0e0539e0ddd8ca9bf9606e661749e92/foundation/src/normalization_representative_change.miz#L129-L173)
at `0215499bb0e0539e0ddd8ca9bf9606e661749e92` matches the published
source and comparison input byte for byte. Only `.relations` and
`.subset` are imported. The proof rederives the needed facts locally.

| #214 lines | [Local lines](src/common_normal_form_region.miz) | Dependency |
| --- | --- | --- |
| 3–90, 116–122 | 3–97 | Graph predicates, composition, preservation, equal fibres and mixed products. |
| 130–161 | 150–181 | Identical hypotheses and both composite map conclusions. The graph of $E$ is bounded by $A\times A$ with exactly the paths through $F,G$, and likewise for $D$ through $F,H$. The two remaining path equations express $FE=F=FD$. |
| 175–428 | 192–445 | Derive totality and single-valuedness of each composite. Read the second edge of a composite given its first edge. |
| 429–685 | 446–702 | Recover $G(F(x))=E(x)$ and $F(E(x))=F(x)$. Derive equality of the fibres of $F$ and $E$. Lines 1265–1288 apply this also to $H,D$. |
| 687–850 | 704–867 | Transfer a specified output across an $F$-fibre. Apply preservation for the first map and transfer for the second. Lines 1289–1300 instantiate both $ED=E$ and $DE=D$. |

1. [TestOutput and Tests](src/common_normal_form_region.miz#L870-L953)
   take $a=E(x)$ and $b=D(x)$. By $DE=D$, the edge $D(a)=a$ is
   equivalent to $D(x)=a$, hence to $a=b$. Swapping the maps uses $ED=E$.
2. [Constancy through Saturation](src/common_normal_form_region.miz#L955-L1105)
   use the shared $F$-value to place both inputs in $A$. Each map
   has the same outputs at these inputs. Carrying the shared output
   in both directions proves the whole-fibre assertion.
3. [Locate](src/common_normal_form_region.miz#L1107-L1164)
   takes a shared output $z$. The two mixed identities give $E(z)=z$
   and $D(z)=z$. Preservation gives $F(z)=F(x)$, so this very $z$
   witnesses the image condition.
4. [Lift and Region](src/common_normal_form_region.miz#L1166-L1256)
   start with a common fixed point $z$ over $F(x)$. Transfer both
   diagonal edges from $z$ to $x$ to recover the common output.
   [Result](src/common_normal_form_region.miz#L1258-L1348) combines
   the tests, saturation and exact inverse image.

## Comparison record

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| #214 module | `044807b85425438220e01e439ec62dc790d82508edbc57666c7f8b04d12835a1` |
| Statement | `bef3f2b398970a4e5514973746ba6eb1f0a7162dbb8c1df4fc943d24b41fdd13` |
| Module | `93d07e0c38e9be7fb4f7e3460bd15508e415d2f0fbfa5cfba4daf7fbbee9f2c9` |

The locked offline comparison returned exit 0, JSON success and empty
stderr. All seven inputs and the executable retained their hashes.
The six-atom limit was unchanged. Static estimates for all 222
justifications were at most six. The verifier reports no per-step counts.

The local screen covered 701 theorem names including stopped drafts.
No matching prior objective was found. The new result identifies the
agreement region even when the two fixed sets differ. A separate finite
check covered 593,265 qualifying triples for carrier sizes zero through
four, including 163,008 with proper nonempty agreement. This check
carries no proof credit.

Comparison only. No replay, formal admission, coverage credit, pin,
signature, solver, Kernel, TCB, shared environment or merge change.
