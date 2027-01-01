# CV2 · Necessity for ordered closed intervals

[IntervalUnionNecessity](src/interval_union_necessity.miz#L67) is an original
Base result. Let $R$ be a total order on $A$ with $a,b,c,d\in A$ and
$a\le b\le c\le d$. Suppose that for every object $s$,

$$
s\in[a,d]\quad\Longleftrightarrow\quad
s\in[a,b]\ \lor\ s\in[c,d].
$$

Then $b=c$, or $b<c$ and there is no $x\in A$ with $b<x<c$.
Each membership test includes $s\in A$. The intervals can be singletons.
The statement makes no density assumption and constructs no sets.

## Proof

Suppose $b<x<c$ for some $x\in A$. Transitivity gives $a\le x\le d$.
If $x\le b$, antisymmetry gives $b=x$. If $c\le x$, antisymmetry
gives $x=c$. Both equalities contradict strictness. Thus $x$ lies in
the outer interval and in neither piece. [Witness](src/interval_union_necessity.miz#L173)
uses that very $x$ as a counterexample to the supplied equality.
This rules out every strict intermediate point. Since $b\le c$,
distinct endpoints therefore satisfy the cover predicate.

## Scope and provenance

Audit 2912 identified the missing direction in exact2905. The earlier
result assumes overlap or a cover and concludes pointwise equality.
Here the equality is a hypothesis. The only conclusion concerns the
ordered inner endpoints. The local Base search found no equivalent
statement. B142 and B144 concern intersections and clipping, M16
compares covers under restriction, and JX08 treats interval endpoints.

The source retains four order and interval predicates from B144 and four
strict order and cover predicates from M16. The local definition
[exact_union](src/interval_union_necessity.miz#L58) abbreviates the
displayed hypothesis. Only the existing relations and subset modules
are imported. No prior theorem was imported or replayed.

## Verification

The first and only locked, offline native comparison passed on Base
`966bd357269e7e20ad62211fa444f634ef034749` with fixed processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. It returned exit 0,
JSON success and empty stderr. All seven input hashes and the native
tool hashes were unchanged. Static review of 23 steps put the maximum
at six atoms. The verifier emitted no runtime atom counts.

The separate evidence archive is `cv2-interval-union-necessity.tar.gz`.
Independent audit and formal admission remain pending.
