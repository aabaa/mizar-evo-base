# M07 · Restoring the row law by restricting outputs

[Owner request](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8289254809) · [OutputRestriction](src/output_restriction.miz#L94-L103) · [Fixed Base #190](https://github.com/aabaa/mizar-evo-base/blob/0607ba9211af37f97778beccd8bbd150234775d1/foundation/src/rectangle_image_transfer.miz#L382-L440)

**Comparison draft.** The first and only scoped comparison passed.
Independent review and formal admission remain pending.

## Which pairs survive?

Keep #190 RT2's supplied $R\subseteq A\times B$, $S\subseteq B\times C$
and $T\subseteq A\times C$. The graph $S$ is total and single-valued on
$B$. For all objects $x,c$ the exact image condition is

$$xTc\iff\exists b\in B\;(xRb\land bSc).$$

Any two source rows agree or are disjoint. No injectivity is assumed.
For a supplied $D\subseteq C$, test the same $T$ only at outputs in $D$.
This is the row test for $T\cap(A\times D)$. The full image may have
edges outside $D$, and $S$ still maps into $C$.

For $x,z\in A$ write $I=T_x\cap T_z$ and $E=T_x\mathbin{\triangle}T_z$.
These abbreviate edge tests. No row sets need to be constructed.
Write $V_D(x,z)$ for overlapping, unequal rows on $D$. Then

$$
V_D(x,z)\iff
 R_x\cap R_z=\varnothing\ \land\ I\cap D\ne\varnothing\ \land\ E\cap D\ne\varnothing.
$$

Indeed, if the source rows agree, each image path can keep its middle
witness when switching rows. Exactness gives equal output tests, ruling
out any survivor in $E$. The source law therefore forces disjointness.
The formal predicate `apart` includes inequality as in RT2. This follows
from the distinguishing output, even for possibly empty rows. Conversely,
a survivor in $I$ witnesses overlap and one in $E$ refutes agreement in
either orientation. The restricted row law fails iff such a pair exists.

**Restriction creates no violating pair.** The same shared output belongs
to $C$ and agreement on $C$ would imply agreement on $D$. Thus
$V_D(x,z)\Rightarrow V_C(x,z)$ even if other pairs already fail on $C$.

## Exact repair rule

A single $D$ restores the law iff for **each** pair violating it on $C$,

$$I\cap D=\varnothing\quad\text{or}\quad E\cap D=\varnothing.$$

The choice can differ by pair. Removing all common outputs separates the
rows. Removing all distinguishing outputs makes them agree, preserving
any retained collisions. Keeping one output of each kind leaves the
violation intact. Pairs already good need no further condition.

For example, take disjoint rows $\{0,1\}$ and $\{2\}$ with $S(0)=S(2)=p$
and $S(1)=q\ne p$. Keeping only $p$ preserves the collision and repairs
the pair. Keeping only $q$ separates it. Keeping both preserves failure.
The empty cut always works, and $D=C$ gives the full RT2 diagnosis.

## Dependency and use

The seven-input scope excludes a direct #190 import. The proof uses its
native definitions and derives the needed implications locally.
All parent lines below refer to `0607ba9211af37f97778beccd8bbd150234775d1`.

| #190 RT2 lines | M07 use |
|---|---|
| 6–29, 37–55, 383 | [Definitions](src/output_restriction.miz#L6-L49) and [premises](src/output_restriction.miz#L94-L108) retain the source law, typing, total map and exactness. Only the cut is added. Totality and uniqueness are retained for scope. Copying paths needs only exactness. |
| 388–440 | [Exact, CopyPath, Match](src/output_restriction.miz#L111-L163) feed [Disjoint](src/output_restriction.miz#L220-L247) via agreement on retained outputs. |
| 354–380, 507–528 | [Witness tests](src/output_restriction.miz#L51-L78) use $D$ for output bounds. [Difference](src/output_restriction.miz#L166-L217) proves both directions of the distinguishing-output test. |
| 442–504, 530–566 | [Complete and Obstruction](src/output_restriction.miz#L314-L386) introduce and eliminate the two keys on $D$. Obstruction specializes the parent argument. |

[NoNew and Pairs](src/output_restriction.miz#L250-L311) track the same keys
across domains. [Criterion and both repair directions](src/output_restriction.miz#L388-L445)
use this implication to quantify only over full-domain violations.
B80 already covers inheritance from a globally rectangular relation.
No separate credit is claimed for that consequence, B75 agreement
transport, or the unrestricted RT2 test. RT1 and B84 are unused.

## Saved comparison

Base `966bd357269e7e20ad62211fa444f634ef034749` and processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. The seven unchanged inputs
were the new module, both Cargo manifests, lockfile, Foundation library
root, relations and subset. Locked offline metadata and verification
each exited 0 with empty stderr. Verification returned `success=true`.
The static count covers 82 justifications, at most six atoms each, and
five witness introductions. It is a source check, with no runtime atom
trace. Processor identity uses saved provenance and binary hashes.

Source SHA-256 `096a835924a7ee33c6194abeb1f5501410a070fa4dbf6789795b731cb3da8409`.
The local archive `m07-output-restriction.tar.gz` records the parent
checks, prior-work screen, static audit, frozen inputs and raw result.
No parent replay, pin, signature, trust change, admission or merge.
All earlier STOP, HOLD and NO-RETEST decisions remain in force.
