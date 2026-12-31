# B98 · One-sided comparison of two closures

[OneSidedClosureComposition](src/one_sided_closure.miz#L103) is an original
Base draft. Let $c,d$ be extensive, monotone, idempotent self-maps of a
poset $D$. Then

$$
(\forall x\in D,\ c(d(x))\le d(c(x)))
\quad\Longleftrightarrow\quad
d[\operatorname{Fix}(c)]\subseteq\operatorname{Fix}(c).
$$

Under either condition, $h=d\circ c$ is a closure and
$$
h[D]=\operatorname{Fix}(h)=\operatorname{Fix}(c)\cap\operatorname{Fix}(d).
$$

On $0<1<2$ take $c=(1,1,2)$ and $d=(0,2,2)$ in input order.
The two maps are incomparable. Here $c\circ d=(1,2,2)$ and
$d\circ c=(2,2,2)$. The inequality is strict at $0$. The first
composite sends $0$ to $1$ and $1$ to $2$, so it fails idempotence.
The second maps onto the sole common fixed point $2$.

## Argument

* [Necessity](src/one_sided_closure.miz#L176). If $c(x)=x$, then
  $d(x)\le c(d(x))\le d(c(x))=d(x)$. Antisymmetry gives the required loop.
* [Sufficiency](src/one_sided_closure.miz#L237). The point $c(x)$ is
  fixed by $c$, so preservation makes $b=d(c(x))$ fixed by $c$.
  From $x\le c(x)$ obtain $d(x)\le b$, then $c(d(x))\le c(b)=b$.
* [Outputs](src/one_sided_closure.miz#L370). The same $b$ is fixed by
  $d$ and satisfies $x\le c(x)\le b$. Conversely, a common fixed
  point $y$ [reaches itself](src/one_sided_closure.miz#L455) through
  $y$. This gives surjectivity onto the common fixed points, the exact
  loop criterion and idempotence.
* [Leastness](src/one_sided_closure.miz#L507). For any common fixed
  $y\ge x$, monotonicity twice gives $c(x)\le y$ and $b\le y$.
  Thus an output at a larger input bounds every output at the smaller
  input. Equal inputs give uniqueness by antisymmetry.

## Graphs and scope

The [public conditions](src/one_sided_closure.miz#L6) use $R$ for the
order and $C,E$ for the graphs of $c,d$. Each graph is bounded by
$D\times D$, total with outputs in $D$, and single-valued. Every
output has a loop. The comparison tests both two-edge paths from the
same input. Their existence follows from the map conditions.

[BoundedPathGraph](src/one_sided_closure.miz#L75) separately supplies
the graph $H$ by Separation on $D\times D$, with a middle point in $D$.
The main result works for every $H$ satisfying that exact equation.
[Totality](src/one_sided_closure.miz#L316) uses successive local
witnesses. The argument includes the empty carrier. Only the parent
modules `.relations` and `.subset` are imported.

The local screen covered 331 saved comparisons in 88 series, including
18 ending nonzero, plus the subsequently completed B95 preorder run.
No equivalent claim or STOP was found. Base #93 treats a single closure.
Base #95 compares the operators themselves and requires commutation for
its composite result. B36 uses fixed points **and** fibers to characterize
commutation. B78 concerns agreement on restricted subsets. The generator
STOP and B58 concern supplied suprema and least extensions, respectively.
The new claim is the one-sided criterion with its closure consequence.
The bounded construction and previously achieved cases receive no separate
credit.

## Local comparison

The sole comparison 001 passed. Metadata and verification both ran with
`--locked --offline`, exited 0 and emitted empty stderr. Verification
returned `success=true`. All seven input hashes agreed across four snapshots.

| Item | Identity |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Module SHA-256 | `312c17b6fbd80bec592c8eb9025f29eba84394af41ed3ec36cef42b935bac4ca` |
| Statement file SHA-256 | `9d95d302c063f1840a6da2cc3f55a05b5d98357b9d88fd3b5568e4263b15143e` |

Finite checks used all orders compatible with the natural listing on
zero through five points. Across 408 orders and 15,567 ordered pairs of
closures, the two conditions agreed in every case. Among 14,200 qualifying
pairs, 1,217 had unequal composites. All qualifying pairs passed the
closure, range, fixed-point and leastness checks.

The fixed executable matches the saved processor record with the six-atom
limit unchanged. No independent build attestation or runtime atom trace
was available. Local comparison only, pending independent review.
