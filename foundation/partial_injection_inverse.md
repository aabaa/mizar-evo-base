# B71 · The inverse of a partial injection

**Local draft.** [Formal #39, owner direction](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8246704544)
 · [Theorem and proof](src/partial_injection_inverse.miz#L46)

## Statement

Let $R\subseteq A\times B$ and $S\subseteq B\times A$ each have at
most one output per input and at most one input per output. Suppose

$$R\circ S\circ R=R,\qquad S\circ R\circ S=S.$$

Then $S=R^{-1}$. The source states this conclusion as
$\forall a,b\ (aRb\iff bSa)$. The product bounds ensure that every member
of either graph is an ordered pair, so the edge test determines the
entire relation. Neither graph needs to be total. No domain or range
equalities are assumed.

## Edge argument

Fix arbitrary objects $a,b$ with $aRb$. The first equation supplies
objects $u,v$ with $aRu$, $uSv$ and $vRb$. Single-valuedness at $a$
forces $u=b$. Thus $v$ witnesses $bSv$ and $vRb$. Injectivity at $b$
forces $v=a$, giving $bSa$.

Conversely, fix $bSa$. The second equation supplies $c,d$ with
$bSc$, $cRd$ and $dSa$. Single-valuedness of $S$ gives $c=a$ and
injectivity of $S$ gives $d=b$. Hence $aRb$.

The [local implication](src/partial_injection_inverse.miz#L67) uses
uniqueness only for the outer factor. It is [applied twice](src/partial_injection_inverse.miz#L194).
Only the inclusions of the individual graphs into their respective
three-step compositions are needed. Witnesses come from an existing
edge, so empty graphs require no separate choice.

For distinct $a,c$ and distinct $b,d$, take $R=\{(a,b)\}$ and
$S=\{(b,a),(d,c)\}$. The first equation holds. The second fails on
$(d,c)$, illustrating why the reverse inclusion needs its own argument.

## Scope and evidence

B56 comparison 001 remains closed. Its archived statement assumes
exchanged supports and two partial identity equations. Its proof also
asks for a bounded inverse construction and uniqueness among candidates.
B71 uses neither those obligations nor the stopped input. The archive
and its manifest were checked before drafting. The wider screen covered
310 saved attempts.

The [source](src/partial_injection_inverse.miz) imports only
`relations` and `subset`. Six private predicate definitions follow
the Base B67 and B48 conventions locally. The public theorem spells out
both partial injections and both quantified path laws.

| Comparison 001 | Recorded value |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Existing comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Module SHA-256 | `a020ed5db1607a9f5d94be14822098524536f21138b33af37a27d031efc95410` |
| Statement SHA-256 | `7493cf32b3a15f0a2d62ddfeb7f3f734219f3f1be4e1d51c679a4508fe9cd669` |
| Locked, offline metadata and verification | Both exited 0. Verification returned `success=true` once. |

All seven input hashes stayed unchanged. The six-atom limit remained
in place. Separately, enumeration for carrier sizes 0 through 4 checked
56,877 pairs. Exactly 499 satisfied both equations, each with the stated
inverse. Each equation alone admitted 2,110 additional pairs.

Independent external review remains pending. No replay, new rule,
Kernel or TCB change, signature, formal acceptance or pin change.
