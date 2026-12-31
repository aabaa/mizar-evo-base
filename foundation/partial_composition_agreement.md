# B50 · Domain and agreement of partial composites

[PartialCompositionAgreement](src/partial_composition_agreement.miz#L92-L116)
is an original Base draft for [Formal #39, B50](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8238908194).
Its first isolated comparison passed. Independent review is pending.

Let $R:A\rightharpoonup B$ and $S,T:B\rightharpoonup C$ be single-valued
graphs in the indicated products. The theorem
[constructs four sets](src/partial_composition_agreement.miz#L969-L1062).
They are $H=S\circ R$, $K=T\circ R$, $D=\operatorname{dom} S$ and
$E=\operatorname{dom} H$. It proves

$$
E=\{x\in A\mid \exists b\in D\; (x,b)\in R\},
\qquad
H=K \iff S\cap (\operatorname{ran}R\times C)
          = T\cap (\operatorname{ran}R\times C).
$$

Here the inverse image is existential. An empty row of $R$ contributes
nothing to $E$. An empty $R$ gives two empty composites and two empty
restrictions for any $S,T$.

## Where the witnesses enter

1. [Build the graphs](src/partial_composition_agreement.miz#L172-L383).
   Separate from $A\times C$ the pairs connected by a two-edge path.
   The endpoint bounds ensure every such path contributes its pair.
   Two paths from the same input have the same middle point by
   single-valuedness of $R$. Single-valuedness of the second graph then
   gives the same output.
2. [Compute the domain](src/partial_composition_agreement.miz#L386-L554).
   Separate occupied rows inside $B$ and $A$. Given $(x,z)\in H$, open
   its path through $b$. Use $z$ to witness $b\in D$, then $b$ to witness
   the inverse image. Conversely, given $(x,b)\in R$ with $b\in D$,
   take an actual output $z$ of $S$ at $b$. The path through $b$ gives
   $(x,z)\in H$. This argument works for relations.
3. [Recover a reached row](src/partial_composition_agreement.miz#L657-L762).
   For $y\in\operatorname{ran}R$, take $x$ with $(x,y)\in R$.
   If $(x,z)\in H$ arises through $u$, then $(x,u)\in R$ as well.
   [Peel](src/partial_composition_agreement.miz#L244-L279) uses
   single-valuedness of $R$ to conclude $u=y$. Thus $(y,z)\in S$
   exactly when $(x,z)\in H$. The same $x$ works for $T,K$, so $H=K$
   recovers agreement for every candidate output, including empty rows.
4. [Transfer a path](src/partial_composition_agreement.miz#L764-L916).
   For the converse, the middle point of a path already lies in
   $\operatorname{ran}R$. Equal restrictions transfer its second edge
   unchanged in either direction. This needs no uniqueness.
5. [Apply bounded extensionality](src/partial_composition_agreement.miz#L556-L655).
   Decompose an arbitrary member of each rectangle as an ordered pair.
   Outside that rectangle both intersections are empty, and the product
   bounds exclude any extraneous members of either composite. This
   upgrades the pair tests to set equalities.

## Why single-valuedness matters

Take $A=\{a\}$, $B=\{b,d\}$ with $b\ne d$, and $C=\{c\}$. Let
$R=\{(a,b),(a,d)\}$, $S=\{(b,c)\}$ and $T=\{(d,c)\}$.
Both composites are $\{(a,c)\}$, but the restrictions to the range
of $R$ are distinct. The two paths use different middle points.

## Scope and evidence

The screen covered 291 saved attempts in 48 series, including 169 nonzero
exits. No equivalent result or STOP was found. SurjectionCancellation
assumes a total surjection. B32 considers equalizers of total maps.
B49 constructs a largest agreement region for two partial maps. B50
uses the range of a supplied partial map directly. Local path and
product arguments adapt B34, B41 and B47. Only the existing
`.relations` and `.subset` definitions are imported.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement | `2b43ecf8291a3ff27378828348799eea0fadec4dfc4a5c7bea33687de1dca7bd` |
| Module | `6aea557cb54a0171da4d733fb0ed38dacc774a4e9d495ce0babb7c7b6e454b6b` |

Run 001 was the only comparison. Locked/offline metadata and verification
exited 0 with empty stderr and the six-atom limit unchanged. All seven
input hashes matched before and after the run. Separate finite checks
covered 9,866 domain cases and 430,276 partial-map triples on carriers
of sizes 0 through 3. Among all 4,096 relation triples on two points,
the 332 failures of the forward implication all had a multivalued $R$.
The finite checks carry no proof credit.

Isolated draft only. No replay, combined verification, change to pins,
import authority or Kernel/TCB, admission or coverage claim.
