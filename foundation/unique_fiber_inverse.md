# B70 · The greatest domain for a single-valued converse

**STOP on comparison 001.** The fixed verifier returned
`kernel.theorem.unproved` without a step location. The
[original submission](comparison/unique_fiber_inverse.miz.stopped#L84-L101)
is preserved outside the active package. The argument below is a
mathematical proof only.

## UniqueFiberInverse

Let $R\subseteq A\times B$ be any relation. For $y\in B$ write
$F_y=\{x\in A\mid (x,y)\in R\}$. Define

$$
I=R^\smile,\qquad U=\{y\in\operatorname{ran}R\mid |F_y|=1\},
\qquad J=I\cap(U\times A).
$$

Then $J$ is a function with domain exactly $U$. For every
$V\subseteq\operatorname{ran}R$,

$$
I\cap(V\times A)\text{ is single-valued}
\quad\Longleftrightarrow\quad V\subseteq U.
$$

Thus $U$ is the **greatest** admissible range subset. Every admissible
restriction is contained in $J$. For a partial map $R$, this gives
the partial inverse on exactly its singleton fibers. The statement
also allows several outputs from one source.

## Proof

[Separate the converse](comparison/unique_fiber_inverse.miz.stopped#L103-L188)
inside $B\times A$. The bound on $R$ ensures that every reversed pair
fits. For any $V$, the row at $y$ in $I\cap(V\times A)$ is the whole
fiber $F_y$ if $y\in V$, and empty otherwise.

* [Necessity](comparison/unique_fiber_inverse.miz.stopped#L191-L250).
  Suppose the restriction is single-valued. Each $y\in V$ has a source
  because $V\subseteq\operatorname{ran}R$. Any two sources give two
  values of the retained row and hence coincide. Thus $y\in U$.
* [Sufficiency](comparison/unique_fiber_inverse.miz.stopped#L253-L302).
  If $V\subseteq U$, two values of a retained row are sources in
  the same singleton fiber. They coincide.
* [Attainment](comparison/unique_fiber_inverse.miz.stopped#L305-L361).
  Apply sufficiency to $V=U$. Each $y\in U$ has a source $x$,
  and the edge $(y,x)$ belongs to $J$. No row outside $U$ occurs.
  Separating $U$ inside the actual range excludes empty fibers,
  which would otherwise pass the at-most-one test vacuously.

For example, take $R=\{(0,a),(1,a),(2,b)\}$ with $B=\{a,b,c\}$.
The collision at $a$ excludes both reverse edges, and $c$ has no
source. Hence $U=\{b\}$ and $J=\{(b,2)\}$. An arbitrary functional
subgraph of $I$ could add $(a,0)$ or $(a,1)$. Neither addition keeps
the full row at $a$. This explains the restriction on competitors.

## Distinctness

With the same $R$ and a supplied return map $S=\{(a,0)\}$, B61 keeps
$a$ on the return side of its greatest mutual inverse restrictions.
B65 recovers $(0,a)$ in $R\cap S^\smile$. Both answers depend on $S$.
B70 takes only $R$ as graph data. The earlier `IsolatedEdgeInverse`
tests uniqueness at both ends. For $R=\{(0,a),(0,b)\}$ it retains
neither edge, while B70 keeps both reversed edges. The stopped
`TransversalRestriction` varies a set of sources of a total map.

The screen covered 309 saved comparisons across 66 series and the
available Foundation history. B55, B59 and B60 start with partial
injections. B67 uses global uniqueness for containment. B56's stopped
inverse uniqueness problem assumes return identities. B53, B58 and
B68 stopped on composite agreement, closure extension and disagreement.
The other available B51–68 results concern preimages, closure, information
loss, normalization, idempotence and local units. No separate B63 or B64
record was located. No equivalent theorem or matching STOP was found.

## Limited comparison

| Record | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Existing executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Submitted module | `bd8e8c964e6e7009453fded9566878fbf74fb25cf8f0d8f3fbc06916363cfdf0` |
| Statement | `fa7b991e4946a074d47609cbbb0550124f8e3708797bc6f709731bfd5ba2e1c5` |

This original Base draft imports only relations and subset. Locked,
offline metadata exited 0 and verification exited 1. Both stderr streams
were empty. The seven input hashes matched after each stage. The
six-atom bound was unchanged. No retry, earlier proof replay, build,
installation, pin change, admission or coverage claim.

Supplemental enumeration for carrier sizes zero through four checked
74,963 relations and 1,011,473 range subsets, including 186,207
single-valued restrictions. Independent column counts agreed.
These finite checks leave the verification STOP in place.
