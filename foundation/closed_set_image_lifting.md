# Transporting forward-closed sets

Let $R\subseteq A\times A$, $S\subseteq B\times B$, and let $H$ be
the graph of a total map $h:A\to B$. A subset is **forward closed**
when every edge starting in the subset also ends there. The
[Base module](src/closed_set_image_lifting.miz) defines both images
by bounded separation and proves two independent statements.

## Inverse image under edge preservation

**ClosedInverseImage.** Suppose $xRz$ implies $h(x)S h(z)$. If
$V\subseteq B$ is $S$-closed, then $h^{-1}[V]$ is $R$-closed.

Take $x\in h^{-1}[V]$ and $xRz$. The inverse image supplies
$u=h(x)\in V$. Totality supplies $y=h(z)\in B$. Preservation gives
$uSy$, so closure of $V$ gives $y\in V$. This same $y$ witnesses
$z\in h^{-1}[V]$.

## Direct image under edge lifting

**ClosedImageByLifting.** Suppose that for every $x\in A$ and $y\in B$,

$$
h(x)S y \ \Longrightarrow\
\exists z\in A\ \bigl(xRz\ \land\ h(z)=y\bigr).
$$

If $U\subseteq A$ is $R$-closed, then $h[U]$ is $S$-closed.
Indeed, given $u\in h[U]$ and $uSy$, take $x\in U$ with $h(x)=u$.
Lift the edge **from this $x$**. Since $xRz$, closure puts $z$ in $U$.
Since $h(z)=y$, this $z$ witnesses $y\in h[U]$. The argument needs
neither edge preservation nor a choice of representatives.

## Why surjectivity cannot replace lifting

Take the identity map on $\{0,1\}$, $R=\varnothing$ and
$S=\{(0,1)\}$. The map is surjective and preserves every $R$-edge.
The set $\{0\}$ is $R$-closed, but its image has an outgoing $S$-edge
to $1$. The preimage of $1$ supplies no successor of $0$.

Conversely, the inclusion $\{0,1\}\hookrightarrow\{0,1,2\}$ lifts
every required edge for $R=\{(0,1)\}$ and $S=\{(0,1),(2,2)\}$.
The loop at $2$ has no source in the image. Empty subsets also satisfy
both conclusions, since their images and inverse images are empty.

These are original Base candidates using only the existing relations
and subset modules. The single locked, offline comparison passed on
Base `966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` and its six-atom limit.
All seven frozen input hashes matched afterward. Formal #474 remains on HOLD.
