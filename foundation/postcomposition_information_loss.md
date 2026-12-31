# B54 · Agreement after a partial injection

[PostcompositionInformationLoss](src/postcomposition_information_loss.miz#L119-L144)
is an original Base draft. Its sole isolated comparison passed.

Let $R,S:A\rightharpoonup B$ be partial maps and
$T:B\rightharpoonup C$ a partial injection. Define
$\operatorname{Eq}_A(F,G)$ to consist of the inputs in $A$ where the
two graph rows have exactly the same members. Two empty rows agree.
Put $E=\operatorname{Eq}_A(R,S)$ and
$D=\operatorname{Eq}_A(T\circ R,T\circ S)$. Then

$$
D=E\mathbin{\dot\cup}
  \bigl((A\setminus E)\setminus
  (\operatorname{dom}(T\circ R)\cup\operatorname{dom}(T\circ S))\bigr).
$$

The second part consists of **new agreement**. Both composite rows are
empty there. One original row may already have been empty.

For example, take $A=\{a\}$, $B=\{b,c\}$, $C=\{d\}$,
$R=\varnothing$, $S=\{(a,b)\}$ and $T=\{(c,d)\}$.
The edge $(a,b)$ witnesses disagreement, but $b$ has no outgoing edge
in $T$. Thus $E=\varnothing$ and $D=\{a\}$. Exchanging the two maps
gives the other orientation. Two distinct defined values outside
$\operatorname{dom}T$ also give new agreement.

## Proof

1. [Represent a composite edge](src/postcomposition_information_loss.miz#L147-L248)
   from $x$ to $z$ by a middle $b$ with $xFb$ and $bTz$, for
   $F=R$ or $S$. Its row survives exactly when some $xFb$ has
   $b\in\operatorname{dom}T$. These tests use no value for an empty row.
2. [Preservation](src/postcomposition_information_loss.miz#L250-L328).
   Equal first rows permit the same middle in either path. When neither
   row survives, there is no output on either side.
3. [Cancellation at a surviving row](src/postcomposition_information_loss.miz#L331-L576).
   Suppose the composite rows agree and $xRbTz$. Agreement gives
   $xScTz$. Injectivity of $T$ gives $b=c$, so functionality of $R$
   and $S$ identifies both original rows with $\{b\}$. The same
   reasoning applies if the surviving path starts in $S$.
4. [Separate the two sets](src/postcomposition_information_loss.miz#L656-L807)
   in $A$ by the original and composite row tests. Steps 2 and 3 give
   the displayed disjoint union. In the mixed case an edge $xSb$
   outside the domain of $T$ cannot have an alternative middle by
   functionality of $S$. An empty $R$ row precludes every path through $R$ at that input.
5. [Reflection](src/postcomposition_information_loss.miz#L809-L847).
   If $T$ is defined on $R[A]$ and $S[A]$, each first edge witnesses
   membership of its output in the corresponding image and extends to a
   path. Two empty composite rows then require two empty original rows.
   Hence **$D=E$**. In particular $T\circ R=T\circ S$ implies $R=S$,
   since the product bounds exclude any other graph members.

## Scope and evidence

B29 compares two inputs of one total map. Here two partial maps are
compared at one input. B53 varies the second factor, B56 identifies an
inverse and B58 compares closure extensions. Their stopped claims are
unused. The proof uses local graph predicates following B49, B50 and B55
and imports only the public Base relations and subset modules.

| Record | Value |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Module SHA-256 | `938e5c53ffc2ba8ed344271a1b3b6e305fcf126cd22520eeafb15cdfb363ccc5` |

The screen covered 298 prior attempts. Locked offline metadata and
verification each exited 0 on run 001 under the unchanged six-atom
limit. There was no replay. On carrier sizes 0 through 3, enumeration
and counting agreed on 247,734 triples, including 118,156 with strict
enlargement and 55,578 with both images covered. These checks give
finite evidence only. External review remains pending. No admission,
pin or shared component changed.
