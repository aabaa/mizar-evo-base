# N3M12 · Three closed intervals

[ThreeIntervalIntersection](src/three_interval_intersection.miz#L138) passed its sole
locked, offline comparison. This original Base draft has no formal admission.
It addresses [owner #39, item 12](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8290558376).

## Exact intersection and deletion

Let $I=[a,b]$, $J=[c,d]$, $K=[e,f]$ in a total order on $A$, with
$a\le b$, $c\le d$, $e\le f$. Each supplied set has the exact
[closed interval law](src/three_interval_intersection.miz#L79).
Assume each pair has a point in common. The three witnesses may differ.

Write $P=I\cap J$, $p=\max(a,c)$ and $q=\min(b,d)$. The overlap of
$I,J$ gives $a\le d$ and $c\le b$ by [transitivity](src/three_interval_intersection.miz#L308).
Together with the ordered endpoints these give $p\le q$.
The [binary intersection proof](src/three_interval_intersection.miz#L372)
shows $P=[p,q]$ and puts both endpoints in $P$.

The other two overlaps give $a,c\le f$ and $e\le b,d$.
Thus [the same cross inequalities](src/three_interval_intersection.miz#L975)
hold for $P,K$, namely $p\le f$ and $e\le q$. Applying the binary
result again yields

$$
u=\max(p,e)=\max(a,c,e)\le v=\min(q,f)=\min(b,d,f).
$$

Both $u,v$ belong to $I\cap J\cap K$, and for every object $x$,

$$
x\in I\cap J\cap K\iff x\in A\ \land\ u\le x\ \land\ x\le v.
$$

The [conclusion](src/three_interval_intersection.miz#L120) witnesses both
pairs of bounds. [Totality](src/three_interval_intersection.miz#L162)
supplies the choices, including ties. The [membership proof](src/three_interval_intersection.miz#L445)
works in both directions.

For deletion choose any interval as $K$ by relabelling. Then

$$
P\cap K=P\iff p\in K\ \land\ q\in K.
$$

Equality carries the two members $p,q$ of $P$ into $K$. Conversely their
membership in $K$ gives $e\le p$ and $q\le f$. The guarded endpoint
test below puts all of $P$ between $e$ and $f$. The interval law for $K$
and [extensionality](src/three_interval_intersection.miz#L657) give equality.
The [application](src/three_interval_intersection.miz#L1008) tests the retained
pair's endpoints. For example, with $I=[0,4]$, $J=[1,5]$, $K=[2,3]$,
the triple has endpoints $2,3$ in $K$, but removing $K$ expands it to $[1,4]$.

## Saved definitions and proof dependencies

The saved [Base #148 source](https://github.com/aabaa/mizar-evo-base/blob/721038dcc1d0d84085b23608a4221c56e414b15b/foundation/src/interval_endpoints.miz#L46-L53)
matches the passing JX08 input byte for byte. Its theorem (lines 73–87)
assumes a partial order on $A$ and two carrier points. It constructs the
interval from singleton rays. For an interval $P=[p,q]$ and $e,f\in A$,
the first clause of `endpoint_tests` (proof lines 284–363) specializes to

```text
encloses(R,P,e,f) iff (has_point(P) implies within_endpoints(R,p,q,e,f))
```

The seven inputs exclude the prior theorem. [Guarded](src/three_interval_intersection.miz#L603)
derives this clause locally for the retained interval. Its nonemptiness
comes from the $I,J$ overlap. [FromK](src/three_interval_intersection.miz#L734)
uses the clause at line 757. No recovery of a second presentation is needed.

| Saved definitions | Prior lines | Local definitions | Uses |
| --- | --- | --- | --- |
| JX08 interval law and nonemptiness | 19–30 | [6–17](src/three_interval_intersection.miz#L6) | 294–304, 308–368, 539–542, 874–912 |
| JX08 enclosure and endpoint inequalities | 32–44 | [19–31](src/three_interval_intersection.miz#L19) | 603–717, 753–759 |
| JX08 endpoint membership | 55–59 | [33–37](src/three_interval_intersection.miz#L33) | 575, 597, 721–759, 1008–1029 |
| B144 order and ordered endpoints | 5–25 | [40–60](src/three_interval_intersection.miz#L40) | 148–159, 389–444 |
| B144 binary extrema | 74–86 | [62–74](src/three_interval_intersection.miz#L62) | 162–291, 763–854, 953–1033 |

Only definitions were reused from the saved modules. B144 studies clipping.
The new step uses two independent overlaps to establish the comparisons
for the second intersection and decides deletion from the first pair alone.

## Comparison record

Base `966bd357269e7e20ad62211fa444f634ef034749`, prebuilt processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`, six-atom limit.
Six unchanged support files and the new module were isolated for one
`mizar verify --locked --offline --message-format json` invocation.
Exit 0, success true, empty stderr. All seven input hashes and the processor
digest matched before and after. Module SHA-256
`779846e4b04b9d80edc2e9db3dc25df86c25c95edc3a575d171d15421e0c96dc`.

The structural screen counted at most six atoms per justification across
190 steps. Independent enumeration on chains of sizes one through eight
checked 82,488 ordered triples. Of 34,176 pairwise overlapping triples,
19,188 had singleton intersection. All 102,528 deletion tests agreed,
with 62,568 unchanged and 39,960 changed. No replay, admission, pin,
signature, processor change or merge was performed.
