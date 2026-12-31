# B60 · Transferring a relation by a partial injection

[PartialInjectionConjugation](src/partial_injection_conjugation.miz#L204-L259)
is an original local Base candidate. Its first and only isolated
comparison passed. Independent review is pending.

Let $R\subseteq A\times B$ have at most one edge in each row and
column. Put $I=R^{-1}$, $D=\operatorname{ran} I=\operatorname{dom}R$
and $E=\operatorname{ran}R$. Transfer both endpoints by the rule

$$
(u,v)\in T_R(P)\iff
\exists x,z\;((x,u)\in R\land (z,v)\in R\land (x,z)\in P).
$$

The result lies in $E\times E$. The theorem constructs the same $I$
for all inputs. For arbitrary $P$ it proves

$$
T_I(T_R(P))=P\cap(D\times D).
$$

If $P\subseteq D\times D$, the recovered relation is exactly $P$.
The statement gives the same two conclusions for $Q$ independently.
When both relations lie in $D\times D$, it also proves

$$
\begin{aligned}
T_R(Q\circ P)&=T_R(Q)\circ T_R(P),\\
T_R(P^{-1})&=T_R(P)^{-1},\\
T_R(Q^{-1})&=T_R(Q)^{-1}.
\end{aligned}
$$

Here $Q\circ P$ follows $P$ first. The formal statement identifies
sets by their product bounds and edge equivalences. In particular,
the very same $K$ witnesses both sides of the composition law.
No functionality, totality or injectivity is required of $P$ or $Q$.

## Witnesses and proof

| Witness | Construction |
| --- | --- |
| $I$ | Reverse the edges of $R$ inside $B\times A$. |
| $U,V$ | Separate the two images $T_R(P),T_R(Q)$ inside $E\times E$. |
| Recovered sets | Use the intersection terms with $D\times D$ directly. |
| $H,K$ | Retain pairs joined by a path through $P,Q$ in $D^2$ and through $U,V$ in $E^2$. |
| $L,N$ | Reverse $P,U$ in their respective squares. Apply the same construction to $Q,V$. |

1. [Converse and domain](src/partial_injection_conjugation.miz#L264-L484).
   The product bound puts every reversed edge in the transposed
   rectangle. Reversal exchanges the row and column tests. A value
   of $R$ at $x$ is precisely an incoming witness for $x$ in $I$.
2. [Endpoint tests](src/partial_injection_conjugation.miz#L488-L960).
   An original edge and its endpoint images give the two existential
   witnesses. In the reverse direction, column uniqueness identifies
   each original endpoint separately. Conversely, two such edge
   implications characterize the image when the target lies in $E^2$.
   Each target endpoint then has a preimage.
3. [Recovery](src/partial_injection_conjugation.miz#L963-L1092).
   Any pair sent back through $I$ belongs to $P$ and has both endpoints
   in $D$. For the reverse inclusion choose an image of each endpoint
   in $D$ and send the edge back using those same witnesses.
4. [Converse](src/partial_injection_conjugation.miz#L1095-L1252)
   exchanges the endpoints in both implications.
   [Composition](src/partial_injection_conjugation.miz#L1256-L1682)
   uses the first factor to put the middle point $y$ in $D$. Choose
   $w$ with $(w,y)\in I$. Both transferred edges meet at this same
   $w$. Apply the argument through $I$ to lift a target path back.
   [Assembly](src/partial_injection_conjugation.miz#L1684-L1905)
   uses the original two images throughout.

## Why the domain bound matters

Take $R=\{(0,5)\}$ on $A=\{0,1\}$. The relation $A^2$ round-trips
to $\{(0,0)\}$. For $P=\{(0,1)\}$ and $Q=\{(1,0)\}$ both images
are empty, yet $T_R(Q\circ P)=\{(5,5)\}$. The intermediate point
$1$ has no image.

## Local comparison

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Existing executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement | `f3f39f29e970e37d0a8aa2cca332dad83cdf9de79400acc8db3b83a9e14386df` |
| Module | `3bdeaf5f1bd038fbdbc45f92ab4f8dd5911a6fac807a1a3e2267e0d5c93ca29c` |

Screened 303 saved comparisons in 60 series and historical sources.
B17 concerns total isomorphisms and idempotents. B55 covers the
partial inverse and diagonal laws. Neither is imported or claimed
as new. The key-change and location STOPs remain excluded. No B59
or B61 run. The only imports are the baseline relations and subset
modules. All auxiliary definitions are local.

Comparison 001 used separate fresh directories for locked/offline
metadata and verification. Both exited 0 with empty stderr. The fixed
six-atom comparator returned aggregate success. All seven inputs were
unchanged. No installation, replay, new axiom, Kernel, TCB, pin or
admission change.

Supplementary finite checks covered 124 partial injections, 44,440
round trips including 37,389 strict cuts, and 3,158,725 ordered
pairs on the support squares. The counts include disjoint carriers
of sizes 0 through 3 and a shared three-element carrier. These checks
carry no formal proof credit.
