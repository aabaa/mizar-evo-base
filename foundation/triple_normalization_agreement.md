# N9M12 · Agreement of three normalizations

[TripleNormalizationAgreement](src/triple_normalization_agreement.miz#L132-L223)
is an original Base comparison draft for N9M12 in the owner's ninth
message (`Sentinel_aa6f4beff51881918dac9d61e77cf3ae`). The sole comparison
passed. Independent review is pending.

Let $F:A\to B$ and $E,D,H:A\to A$ be total maps. Each $P$ among
$E,D,H$ preserves $F$ and is constant on each fibre of $F$. Write
$R_{PQ}=\{x\in A:P(x)=Q(x)\}$ and $S=\{x\in A:E(x)=D(x)=H(x)\}$.
Then

$$
R_{ED}\cap R_{EH}=R_{ED}\cap R_{DH}=R_{EH}\cap R_{DH}=S.
$$

Each of the four domains is closed under all three maps. In fact,
$x\in R_{PQ}$ iff $T(x)\in R_{PQ}$ for every $T\in\{E,D,H\}$.
The only possible counts of agreeing pairs at an input are 0, 1 and 3.

For example, let the fibres be $\{0,1,2\}$, $\{3,4\}$ and $\{5\}$.
Choose representatives $(E,D,H)$ equal to $(0,1,2)$, $(3,3,4)$ and
$(5,5,5)$ on these fibres respectively. At 3 only $E,D$ agree.
Applying $H$ moves 3 to 4, where exactly the same pair agrees.

## Established conditions used in the proof

Only `.relations` and `.subset` are imported. The saved comparison inputs
for [#214](https://github.com/aabaa/mizar-evo-base/blob/0215499bb0e0539e0ddd8ca9bf9606e661749e92/foundation/src/normalization_representative_change.miz#L129-L173)
and [#226](https://github.com/aabaa/mizar-evo-base/blob/e1ead1bba1fc784fb4a44b41f906eded5e74dc50/foundation/src/common_normal_form_region.miz#L149-L190)
match their published Git objects and source archives byte for byte.
The needed results are proved locally.

The earlier constructions obtain a normalizer $P=GF$ from a total
return map $G:B\to A$ with $FGF=F$. In #214 lines 571–685 this gives
a total endomap preserving $F$ with the same fibres. In #226 lines
956–1018 it gives constancy of the entire output row on a fibre.
N9M12 starts with the three normalizers themselves. It requires no
extension of a choice of representatives to unused values in $B$.
Here $H$ names the third endomap. No mixed identity, saturation,
closure, or agreement law is a premise.

| Established definition or condition | Local derivation and use |
| --- | --- |
| #214 lines 3–34, 64–76, 83–90 | [Graph definitions](src/triple_normalization_agreement.miz#L3-L48) express preservation by a common $F$-value on each edge. The row identity `unchanged_after(T,P)` means $PT=P$. |
| #226 lines 98–104, 114–119, 128–132, 143–147 | [Agreement and constancy](src/triple_normalization_agreement.miz#L49-L75) use a shared output at one input and equality of rows on a common fibre. [NormalDef and TripleDef](src/triple_normalization_agreement.miz#L89-L101) give the exact hypotheses and one shared witness for all three graphs. |
| #226 lines 1020–1105, 1326–1334 | [Carry and Saturation](src/triple_normalization_agreement.miz#L393-L478) transport a witness in both directions. [AlongPair](src/triple_normalization_agreement.miz#L480-L526) obtains the common $F$-value of $x,T(x)$ from preservation and applies `whole_fibers` at that value. [Closure](src/triple_normalization_agreement.miz#L676-L720) uses this for $ED,EH,DH$, including the action of the map outside each pair. |
| #214 lines 789–850, 1056–1067 | [Absorb](src/triple_normalization_agreement.miz#L528-L560) derives $PT=P$ from $F(T(x))=F(x)$ and constancy of $P$. [AlongTriple](src/triple_normalization_agreement.miz#L562-L639) uses all three row identities to retain the same witness $z$ at $T(x)$. [Closure](src/triple_normalization_agreement.miz#L641-L741) supplies those identities. [Result](src/triple_normalization_agreement.miz#L743-L841) applies closure with $T=E,D,H$. |

[Match, Extend and Intersections](src/triple_normalization_agreement.miz#L225-L390)
use single-valuedness of the shared map. Given an $ED$ witness $z$,
an $EH$ witness must equal $z$ by functionality of $E$, and a $DH$
witness must equal $z$ by functionality of $D$. For $EH$ and $DH$,
reverse $DH$ and apply the same argument with $H$ as the shared map.
A triple witness projects to every pair. This proves each equivalence
and excludes each of the three ways exactly two pairs could agree.
All domain identities are expressed by membership at every input,
including when $A$ is empty.

## Comparison record

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| #214 module | `044807b85425438220e01e439ec62dc790d82508edbc57666c7f8b04d12835a1` |
| #226 module | `93d07e0c38e9be7fb4f7e3460bd15508e415d2f0fbfa5cfba4daf7fbbee9f2c9` |
| Statement | `f1398c0cff3ed63112cb803c0e9dfa633c92c65c5d70d89db1187a1719178c82` |
| Module | `82436d94cae4ab600ae6a0d514ebbff615b73ab34f877c26f8c2741f673b559b` |

The initial locked offline comparison returned exit 0, JSON success
and empty stderr. The six Base files and the candidate module matched
the frozen hashes before and after verification. The executable was
unchanged. The six-atom limit was retained. Static estimates for all
117 justifications were at most six. The verifier emits no per-step counts.

The local screen covered 781 theorem names, including stopped drafts.
No equivalent target was found. A separate finite check covered all
8,999 choices of $F,E,D,H$ on labelled carriers of sizes zero through
four. It included 4,800 cases with nonempty proper triple agreement.
The finite check carries no proof credit.

Comparison only. No replay, admission, coverage credit, pin, signature,
Kernel, TCB, solver, shared environment or merge change.
