# G-D and G-E · Enlarging only the left input of an image gap

[GapDirection](src/gap_direction.miz#L75) fixes a relation $R$ and domains
$X,Y$. Write $xRy$ for `ordered_pair(x,y) in R`. At output $y$ write
$H_D$ for a hit from $D$ and $C_{D,Y}$ for a hit from **one source**
belonging to both $D$ and $Y$. The old gap predicate is
$G=H_X\land H_Y\land\neg C_{X,Y}$. All comparisons quantify over outputs.
No image, intersection, enlarged domain or collection of gaps is constructed.

## G-D · One point determines the direction at every output

For an addition of $a$ to $X$, write $G_a$ for the new gap predicate.
The left hit becomes $H_X\lor aRy$. A common hit becomes
$C_{X,Y}\lor(a\in Y\land aRy)$. The right hit stays fixed.

| Membership | Direction at every output | Equality at every output iff |
| --- | --- | --- |
| $a\in Y$ | $G_a\Rightarrow G$ | $a$ reaches no old gap |
| $a\notin Y$ | $G\Rightarrow G_a$ | Every output reached by both $a$ and some source in $Y$ already has a source in $X$ |

By [direction](src/gap_direction.miz#L101), removing an old gap forces
$a\in Y$ and creating a gap forces $a\notin Y$. Membership is independent
of the output. Thus [creation at any output](src/gap_direction.miz#L109)
preserves **every** old gap. The two changes cannot coexist even at
different outputs. Either row allows equality, for instance if $a\in X$.

The [single equality test](src/gap_direction.miz#L33) covers both rows.
Only outputs satisfying $aRy\land H_Y\land\neg C_{X,Y}$ can change.
There the old gap is equivalent to $H_X$, and the new gap is equivalent
to $a\notin Y$. Hence agreement [requires](src/gap_direction.miz#L127)
$H_X\iff a\notin Y$ at every such output, and this
[suffices](src/gap_direction.miz#L146). In the second row an old common
source already supplies $H_X$, so the coverage test can include those
outputs too.

## G-E · Opposite changes require different sources in the supplied domain

For supplied $U$, use the point test $x\in X\lor x\in U$ on the left.
The [new gap](src/gap_direction.miz#L44) is equivalent to

$$
H_Y\land(H_X\lor H_U)\land\neg C_{X,Y}\land\neg C_{U,Y}.
$$

* [Creation at $y$](src/gap_direction.miz#L176) rules out **every**
  $U$-source in $Y$ reaching $y$. The left hit must come from $U$,
  since an old left hit would already give a gap. Choose such a $b$.
  Then $bRy$ and $b\notin Y$.
* [Removal at $z$](src/gap_direction.miz#L214) preserves the two original
  hits. The old gap excludes $C_{X,Y}$, so some $c\in U$ satisfies
  $c\in Y$ and $cRz$.
* [Together](src/gap_direction.miz#L219) the changes supply
  [a pair](src/gap_direction.miz#L266) from the same $U$. If $b=c$,
  membership of $c$ in $Y$ would contradict $b\notin Y$. The event
  hypotheses already force $y\ne z$.

For example, take four distinct inputs with $X=\{p\}$, $Y=\{q,r\}$
and $U=\{q,s\}$. Let only $p,q$ reach $z$ and only $r,s$ reach a
different output $y$. Adding $U$ to the left closes the old gap at $z$
through $q$ and creates one at $y$ through $s$. Opposite membership
alone cannot guarantee a change, as a relation with no edges shows.

## Static comparison and local evidence

The screen used saved statements, source hashes and results before the
single comparison. No earlier proof was copied, imported or rerun.

* [#154, ImageGapEdits](https://github.com/aabaa/mizar-evo-base/pull/154)
  at `1e8bdeb` already characterizes individual creation and closure.
  Those two pointwise equivalences receive no new comparison. G-D compares
  outputs for one fixed point and gives a uniform equality criterion.
* G-A/B, `GapRepair` at `5ddb06f`, adds $U$ to both domains. There every
  $U$-hit is common. Its survival, coverage and irredundancy statements
  do not address the mixed example above.
* OBS1–3, `ObservationIncrement`, remains stopped at
  `kernel.theorem.unproved`. The outside-$Y$ row shares a coverage
  condition with OBS1. There is no separate target for that condition,
  nested gains, order of attribution, joint deletion or uniqueness.
  Here the domains may be incomparable and a hit can close an old gap.

The first and only locked offline JSON verification exited 0 with
`success: true`, null error and empty stderr. All seven inputs retained
their hashes. The isolated package comprised the two Cargo manifests,
lockfile, `foundation/src/lib.rs`, the unchanged `relations` and `subset`
leaves and the new root. Static review counted 34 justifications with
at most six atoms each. Formal admission remains pending.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Source | `ee97a849bce5d1e85b213568153ce4daccd9d45b630ae163d816d69d154e8f43` |
| Raw stdout | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

Independent enumeration edited the left domain directly for all relations
with 0–3 inputs and 0–3 outputs, plus 4 inputs and 0–2 outputs. All 394,652
single-point and 1,423,292 supplied-domain cases agreed. The latter
included 384 mixed changes and 108,752 cases with empty $U$.
