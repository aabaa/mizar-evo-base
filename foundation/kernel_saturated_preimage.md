# Which target subsets have inverse image U?

[KernelSaturatedPreimage](src/kernel_saturated_preimage.miz#L51) is an
original Base theorem. Let $F\subseteq A\times B$ be the graph of a total
function $f$, and let $U\subseteq A$. The kernel relates $x,u\in A$ when
$f(x)=f(u)$. A subset is **kernel-saturated** if it contains every point
related to one of its members.

For every $V\subseteq B$, the [target criterion](src/kernel_saturated_preimage.miz#L77) is

$$
U=f^{-1}[V]\quad\Longleftrightarrow\quad
U\text{ is kernel-saturated}\ \land\ V\cap f[A]=f[U].
$$

Thus a target exists exactly when $U$ is saturated. The
[canonical target](src/kernel_saturated_preimage.miz#L341) is $f[U]$.
It is the unique solution contained in $f[A]$. All solutions have the
form $f[U]\cup D$ for an arbitrary $D\subseteq B\setminus f[A]$.

## Proof

Suppose $U=f^{-1}[V]$. Single-valuedness ensures that each $u\in U$
has its output in $V$. Any $x\in A$ with the same output therefore
belongs to $U$. For $y\in f[A]$, take an $x\in A$ with $f(x)=y$.
If $y\in V$ then $x\in U$, so $y\in f[U]$. Conversely every output
from $U$ lies in $V$. This proves [agreement on the actual image](src/kernel_saturated_preimage.miz#L150).

Conversely assume saturation and agreement. For $x\in U$, totality
gives $f(x)\in f[U]\subseteq f[A]$, hence $f(x)\in V$. If
$x\in f^{-1}[V]$, its output lies in $V\cap f[A]$. Agreement supplies
[a witness](src/kernel_saturated_preimage.miz#L308) $u\in U$ with
$f(u)=f(x)$, so saturation gives $x\in U$.

For example, let $A=\{a,b\}$, $B=\{p,q\}$ and $f(a)=f(b)=p$.
Both $\{p\}$ and $\{p,q\}$ represent $A$, while no target represents
$\{a\}$. If $A$ is empty, every target represents the empty set.

## Source and comparison

Only [relations](src/relations.miz) and [subset](src/subset.miz) are
imported. The bounded image and inverse image use the membership
conditions of RestrictionImage and BoundedRelationPreimage directly.
The proof keeps the graph arguments local to this theorem. The guard
`V in {V}` in the existential holds for every set and allows the proof
to use the witness locally.

One isolated `mizar verify --locked --offline --message-format json`
comparison passed with the six-atom limit, exit 0, JSON success and
empty stderr. The six unchanged Base inputs and the new module retained
their SHA-256 digests.

| Input | Identity |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Verifier SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Module SHA-256 | `c4e90986953a460d25ffe1dee8f44e6b33de6cd4468fef49760d9da458e844e4` |

This local comparison leaves #474 on formal HOLD and all prior
STOP/NO-RETEST decisions in effect.
