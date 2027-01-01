# Middle points across two saturated domains

[CrossSaturation](src/cross_saturation.miz#L81) addresses
[Formal #39, M03](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8289254809).
Let $E,F$ be equivalences on $A$ with supplied equal composites
$P=E;F$ and $Q=F;E$, acting left to right. Let $U$ be $E$-saturated
and $V$ be $F$-saturated in $A$. Suppose $x\in U$, $z\in V$ and $xPz$.

Write $W=U\cap V$ and $M_{EF}=\{y\in A:xEy\land yFz\}$.
Then for **every** representative $m\in M_{EF}$,

$$
\varnothing\ne M_{EF}=[m]_{E\cap F}\subseteq W.
$$

If also $x\in V$ and $z\in U$, the same assertion holds for $M_{FE}$
with its own representative. Neither saturation of $W$ under an
individual factor nor uniqueness of the middle point is required.

## Proof and pointwise dependencies

The [local predicates](src/cross_saturation.miz#L53) package the
endpoint hypotheses, a common witness and the three conclusions.
All sets and relations are supplied. The proof expresses the class
identity pointwise, without constructing a class or an intersection.

[Base #189](https://github.com/aabaa/mizar-evo-base/blob/956ca24b7135b536e74a12cea5d8b78ff0e57723/foundation/src/commuting_equivalence_saturation.miz#L3-L52)
supplies lines 3–52 verbatim, including the seven predicate definitions.
ER1 concerns one cut containing both endpoints. Its two closure arguments
are rederived here for a single arbitrary middle point and separate cuts.
No prior theorem is assumed.

| Step | #189 lines | Application in M03 |
| --- | --- | --- |
| [Read the edge](src/cross_saturation.miz#L276-L300) | 31–44, 86–111 | At $(x,z)$ the forward product gives a path in $A$. |
| [Keep every middle](src/cross_saturation.miz#L125-L171) | 12–16, 25–29, 46–51, 180–213 | In order $R,S$ with cuts $C,D$, use $xRm$ at $(x,m)$ for $C$. Reverse $mSz$ and use $(z,m)$ for $D$. |
| [Exhibit one](src/cross_saturation.miz#L173-L199) | 31–36, 170–179, 218–225 | Open the path and take that same $m$ with both memberships. |
| [Recover the first edge](src/cross_saturation.miz#L202-L237) | 12–29 | Reverse $xRm$. Transitivity at $(m,x,y)$ and $(x,m,y)$ gives $xRy\iff mRy$. |
| [Recover the second edge](src/cross_saturation.miz#L238-L269) | 12–29 | Reverse $ySz$ or $mSy$. Transitivity at $(m,z,y)$ and $(y,m,z)$ gives $ySz\iff mSy$. |
| [Exchange the factors](src/cross_saturation.miz#L302-L353) | 38–44, 90–111 | Use $P=Q$ to read the reverse path, then apply the same proof with $F,E,V,U$ using $x\in V$ and $z\in U$. |

The two edge tests hold for every $y\in A$, so they recover the entire
class even before restricting candidates to $W$. Every recovered point
belongs to $W$ by the closure step.

On a two-by-two grid take $E$ as same row and $F$ as same column.
Both products are universal. With $U$ the top row and $V$ the right
column, the path from top left to bottom right goes through top right.
The reverse order goes through bottom left, outside $W$. Taking
$U=V=A$ instead shows that even with common endpoints the two orders
can give different classes.

## Comparison record

The sole locked, offline comparison at Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` exited 0 with
`success=true`, empty stderr and seven unchanged input hashes.
All 58 justifications were counted statically, with a maximum of six
atoms. The processor provides no per-step telemetry.

| Item | SHA-256 |
| --- | --- |
| #189 ER1/ER2 archive | `dba4c48887ac9e6baf7c7247c8d5d26154f871744f4f7bf852900f2a6dc69363` |
| #189 finite supplement | `e7cf8d2e8c0c3c1f442a05f2c84034522319383f8c91799309ce819b86d39794` |
| M03 source | `d75ec61027823ad1dfb01f780519703995f60e32fd7335b493736f63fa32529f` |

This is a local comparison. Independent audit and formal admission
remain pending. The finite supplement is separate.
