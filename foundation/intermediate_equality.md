# When two paths have the same middle points

[IntermediateEquality](src/intermediate_equality.miz#L90-L96) addresses
[Formal #39, N3M04](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8290531160).
Let $E,F$ be commuting equivalences on $A$, with supplied composites
$P=E;F$ and $Q=F;E$ in left-to-right order. For $xPz$ and $uPv$, write
$M(a,b)=\{m\in A:aEm\land mFb\}$. Then

$$
M(x,z)\cap M(u,v)\ne\varnothing
\iff (xEu\land zFv)
\iff M(x,z)=M(u,v).
$$

Distinct middle predicates are therefore disjoint. The
[definitions](src/intermediate_equality.miz#L67-L88) express equality
by agreement on **every object**. Both predicates are false outside
$A$. The proof constructs no sets and requires no unique middle point.

On a two-by-two grid, let $E$ mean same row and $F$ mean same column.
Both composites are universal. The middle lies in the row of the start
and the column of the finish. Keeping the start fixed and changing the
finish column gives disjoint middle sets. Keeping the finish fixed and
changing the start row does too.

## How the proof uses Base #197

The six fixed package files exclude the candidate article from
[Base #197](https://github.com/aabaa/mizar-evo-base/blob/f7eb749362ac7bb2e6c5ead05085d6b3f1cc5e28/foundation/src/cross_saturation.miz#L3-L87).
Its imports and definitions on lines 3–45 and 60–80 appear verbatim on
[lines 3–66](src/intermediate_equality.miz#L3-L66). The proof rederives
the forward conclusion for both saturated domains equal to $A$.
The reverse product and commutation remain in the statement. Only the
forward product law is needed for two paths in the same order.

| Step | #197 lines | Use in N3M04 |
| --- | --- | --- |
| [Transport](src/intermediate_equality.miz#L104-L173) | 12–29, 202–267 | From $aEm$ get $aEy\iff mEy$. From $mFb$ get $yFb\iff mFy$. |
| [Full domain](src/intermediate_equality.miz#L175-L234) | 63–78, 125–199, 272–300 | At $aPb$ the product provides a witness. All three domain tests reduce to membership in $A$. Every representative recovers the full $E\cap F$ class. |
| [Both edges](src/intermediate_equality.miz#L236-L251) | 81–87 | Obtain the full conclusion separately at $(x,z)$ and $(u,v)$. |
| [Endpoints](src/intermediate_equality.miz#L253-L300) | 202–267 | For $m\in M(x,z)$, symmetry and transport give $uEm\iff xEu$ and $mFv\iff zFv$. |
| [Shared representative](src/intermediate_equality.miz#L302-L370) | 76–78 | Lines 340 and 354 apply both class laws to the same $m,y$. Each predicate on $A$ is equivalent to $mEy\land mFy$. |
| [Endpoint tests imply overlap](src/intermediate_equality.miz#L372-L423) | 63–65, 75 | Line 391 opens left nonemptiness. Both tests transfer that witness to the right path. |
| [Equality implies overlap](src/intermediate_equality.miz#L425-L459) | 63–65, 75 | Line 431 opens right nonemptiness. Agreement transfers that witness to the left path. Line 459 combines the implications. |

## Local comparison

The prior-work screen found no duplicate or stopped objective for these
two forward paths. The sole locked, offline comparison at Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` exited 0 with
`success=true`, empty stderr and seven unchanged input hashes.
The 73 justifications used at most six atoms by static count.
The processor supplies no per-step counts.

| File | SHA-256 |
| --- | --- |
| #197 comparison archive | `770ad4fb62709fbf2b1b2cac53957337ed0343d69997c24061c5493ae3a83271` |
| #197 finite supplement | `b2d4289ffd0a27ab7c0e0d7862a756a18b9fba0887158110922fd5de43574a6f` |
| N3M04 source | `c5f24f0ab14d17b83fb1aae52ff880efa4e738e083a0ca32cd49d00252da5898` |

Independent review of the saved comparison remains pending. Formal
admission, pin changes and merge remain on hold.
