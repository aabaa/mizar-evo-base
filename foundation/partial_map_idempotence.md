# B62 · Idempotence of a bounded partial map

[PartialMapIdempotence](src/partial_map_idempotence.miz#L102-L121)
is an original Base draft. Its first isolated comparison passed.
Independent review is pending.

Let $P\subseteq A\times A$ be single-valued, with domain $D$ and image $I$.
Then

$$
P^2=P\quad\Longleftrightarrow\quad
I\subseteq D\quad\land\quad
\forall y\in I\;\forall z\;((y,z)\in P\Rightarrow y=z).
$$

Together the conditions say that the restriction of $P$ to $I$ is
the identity on $I$. The square is expressed by a two-edge path on
arbitrary endpoints. The product bound ensures that every member of
$P$ is a pair.

**Greatest contained partial identity.** Write $\Delta_U=\{(x,x):x\in U\}$.
Even without idempotence, $H=P\cap\Delta_A$ is a partial identity
contained in $P$. Every partial identity $J\subseteq P$ satisfies
$J\subseteq H$. Under idempotence, $H=\Delta_I$.

## Why the domain test matters

Take $A=\{0,1,2\}$. A dash denotes an absent row.

| $P(0),P(1),P(2)$ | $I\subseteq D$ | Defined rows on $I$ fix their input | $P^2=P$ | $H$ |
| --- | --- | --- | --- | --- |
| – , – , – | yes | yes | yes | $\varnothing$ |
| 1, 1, – | yes | yes | yes | $\{(1,1)\}$ |
| 1, – , – | no | yes | no | $\varnothing$ |
| 1, 0, – | yes | no | no | $\varnothing$ |

An unused input such as 2 causes no problem. In the third row, 1 is
both an output and an undefined input. The edge from 0 disappears on
squaring. In the fourth row, both second steps exist but change their
values. The empty graph also works on the empty carrier.

## Proof and witnesses

1. [Separate the domain](src/partial_map_idempotence.miz#L123-L210)
   from $A$ by existence of an outgoing edge. Both endpoints of every
   edge belong to $A$, so this gives the exact domain. The image is
   the existing `graph_range(P)`.
2. [Factor an edge](src/partial_map_idempotence.miz#L212-L333)
   $(x,y)\in P$ through a middle point $u$ by the square law.
   Single-valuedness at $x$ gives $u=y$. The loop $(y,y)$ witnesses
   $y\in D$, and single-valuedness at $y$ forces every value there to be $y$.
3. [Conversely](src/partial_map_idempotence.miz#L335-L447), for an edge
   $(x,z)$ the domain condition supplies a next edge at $z$. Its value
   must be $z$, so take $z$ as the middle point. For a path through $y$,
   the second edge ends at $y$ and the first edge already gives the result.
4. [Separate the loops](src/partial_map_idempotence.miz#L449-L583)
   from $P$. Every member of a competing graph belongs to $P$ and
   has the form $(x,x)$ with $x\in A$. This proves graph inclusion.
   Each loop supplies its own preimage, and under the square law every
   image point supplies its loop. [Both witnesses](src/partial_map_idempotence.miz#L585-L649)
   are fixed before testing any competitor.

## Scope and evidence

The screen matched 303 previous records and added B60 for 304 in all,
including 172 nonzero exits. No equivalent target or matching STOP was
identified. Earlier total self-map splitting assumes every row exists.
B21 concerns least units, and B61 concerns inverse restrictions, which
can retain a two-cycle. This proof uses local elementary row and path
arguments following B21 and B30/B35. Only the parent relations and
subset modules are imported.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Fixed executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement | `922995ae58a778cc5f0258012217be9e2f0a14d47d0067ae988a8e01b90ec47a` |
| Module | `d5f9bccc9770ab4f5a19ff525f9782c8814cf0a37c8a3f89c4471dcc1e1f8510` |

Comparison 001 is closed. Locked, offline metadata and verification both
exited 0 with empty stderr and seven unchanged inputs. The existing
six-atom bound was unchanged. The verifier reports aggregate success
without a per-step trace.

Supplemental checks covered all 8,477 partial maps on carriers of sizes
zero through five, including 673 idempotents, and 259,385 comparisons
with partial identities. Independent counts agreed. These examples and
counts carry no proof credit.

Local draft only. No old comparison replay, new axiom, ordinary admission,
coverage claim, pin or processor change.
