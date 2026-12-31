# B79 · Rectangle completion and the converse composite

[RectangleComposite](src/rectangle_composite.miz#L30) is an original Base
draft for arbitrary $R\subseteq A\times B$. Read composition from left
to right. Then

$$
R\,;\,R^{-1}\,;\,R=R
\quad\Longleftrightarrow\quad
\forall x,y,z,w\quad (xRy\land zRy\land zRw)\Rightarrow xRw.
$$

The theorem spells out equality on all pairs. The left side tests whether

$$
\forall x,w\quad
\bigl(\exists y\ (xRy\land \exists z\ (zRy\land zRw))\bigr)
\iff xRw.
$$

The middle step $yR^{-1}z$ reads $zRy$. Both outer edges give the
required endpoint bounds, and $R$ contains only pairs. Thus the edge
test expresses equality of the relations without assuming a supplied
inverse or composite.

## Proof

1. [The unconditional inclusion](src/rectangle_composite.miz#L47)
   uses the same edge three times. From $xRw$, take $y=w$ and $z=x$.
   The path $x,w,x,w$ witnesses membership in the composite.
2. [Suppose equality holds](src/rectangle_composite.miz#L69).
   Given $xRy,zRy,zRw$, use $z$ as the common source of $y,w$ and
   $y$ as the first intermediate point. Equality gives $xRw$.
3. [Suppose rectangles complete](src/rectangle_composite.miz#L110).
   For a composite edge, unpack [the first witness](src/rectangle_composite.miz#L133)
   $y$ and [the second witness](src/rectangle_composite.miz#L143) $z$.
   The resulting three edges give $xRw$ by completion. This is the
   reverse inclusion.

For example, $\{(a,b),(c,b),(c,d)\}$ with $a\ne c$ and $b\ne d$
gains $(a,d)$ under the composite. Adding that edge gives a complete
two-by-two relation satisfying the equality, with two outputs at each
source and two sources at each output. The empty relation also satisfies it.

## Scope and comparison

The screen covered 317 saved comparisons in 74 series. Both original
B76 files match [#125](https://github.com/aabaa/mizar-evo-base/pull/125)
at `aec67f4`. B76 relates the same corner law to equal or disjoint rows.
B71 assumes two triple identities for partial injections to identify an
inverse. B27 STOP compares two-step composites with diagonals. B56 STOP
concerns inverse uniqueness, and B73 STOP concerns empty products.
None of these is used as a lemma. The proof imports only Base
`relations` and `subset` and cites only its own definitions and local claims.

| Local comparison 001 | Record |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement SHA-256 | `471100bf891d0b53890b1e7b66353dd22113410a3108ab3da764311e82312f0e` |
| Module SHA-256 | `d34425be43fd1d2628dc783fcf55f754e0e2e0f952edfeb08ea00ff0f5ee4d70` |
| Locked offline metadata and verification | Both exited 0 with empty stderr. Verification returned `success=true`. |

The single comparison preserved all seven inputs and the fixed six-atom
limit. A separate finite check covered every relation for source and
target sizes zero through four. Exactly 3,499 of 74,963 relations gave
equality. In each case of strict inclusion the added edges were exactly
the missing corners.

Local draft pending independent review. No earlier proof was replayed.
All STOPs stand. No Kernel, pin, formal Gate or admission change.
