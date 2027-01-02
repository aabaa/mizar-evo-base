# Which replacements give a minimal rectangular generator?

[MinimalGeneratorExchangeClasses](src/minimal_generator_exchange_classes.miz#L143)
is an original Base comparison candidate for N12M01. Fix an ambient set
$R$ and put $H(U)=R\cap(\operatorname{dom}U\times\operatorname{ran}U)$.
Let $S\subseteq R$ consist of ordered pairs and be inclusion-minimal for
$H(S)$. Choose $e=(a,b)\in S$ and $f=(c,d)\in H(S)\setminus S$.
Write $D=S\setminus\{e\}$ and $T=D\cup\{f\}$. A start or end is
**dedicated** to an edge if no other edge in the indicated family has
that coordinate on the same side.

## Candidate classes

The table tests the deleted edge in $S$. Each entry gives exactly the
candidates for the indicated outcome. “Safe” means that no survivor has
either conflict below. All tests use just $S,D$ and the coordinates of $f$.

Dedicated sides of $e$ | $H(T)=H(S)$ | $T$ minimal for $H(T)$ | $T$ minimal for $H(S)$
---|---|---|---
Start alone | $c=a$ | $c=a$ and safe | $c=a$ and safe
End alone | $d=b$ | $d=b$ and safe | $d=b$ and safe
Both | Impossible | $(c=a$ or $d=b)$ and safe | Impossible

There is no fourth case since $S$ is minimal. The
[final two equivalences](src/minimal_generator_exchange_classes.miz#L169)
quantify over **every subset** of $T$. No finiteness assumption is needed.
For example, take $S=\{(0,1),(1,0)\}$ and $R=S\cup\{(0,0)\}$.
Replacing $(0,1)$ with $(0,0)$ gives a minimal generator for a smaller
cut. It loses the end $1$.

## The exact obstruction at a surviving edge

For $g=(x,y)\in D$, [ConflictDef](src/minimal_generator_exchange_classes.miz#L96)
tests whether either of the following holds.

* Only the start was dedicated in $S$, $c=x$, and **another edge of $D$**
  still ends at $y$.
* Only the end was dedicated in $S$, $d=y$, and **another edge of $D$**
  still starts at $x$.

These are precisely the cases where $g$ has no dedicated side in $T$.
Indeed, in $T\setminus\{g\}$ a witness for $x$ comes from
$D\setminus\{g\}$ or from $c=x$. The dual statement holds for $y$.
The remainder cannot witness both sides by minimality of $S$, and $f$
cannot witness both since $f\ne g$. Thus one witness comes from each.
The side witnessed in the remainder was already shared in $S$, so the
other was the only dedicated side. This proves both directions of the
[pointwise test](src/minimal_generator_exchange_classes.miz#L1386).

For a cut-preserving replacement with $c=a$, no survivor starts at
$a$. Only a survivor with sole dedicated end $d$ can be harmed. Its
shared start differs from $a$, so deletion cannot free that start.
The case $d=b$ is dual. In particular the first row of the table excludes
exactly the ends dedicated to survivors with a shared start, and the
second excludes exactly the starts dedicated to survivors with a shared end.

For example, let $S=\{(0,1),(1,0),(1,2),(2,1)\}$ and $R=S\cup\{(0,0)\}$.
Replacing $(0,1)$ with $(0,0)$ restores the cut but takes the sole
dedicated end of $(1,0)$. Its start stays shared with $(1,2)$.
Instead delete $(1,2)$ and insert the same pair. Now $(1,0)$ gains
a dedicated start and survives. The new pair itself shares both sides,
so $T$ still fails minimality. Checking the inserted edge matters even
when every survivor passes.

## Proof dependencies and new steps

The seven-file comparison allows one candidate module. It includes the
needed local derivations from the supplied sources. Git, published files
and saved comparison bytes agree for both parents.

* [#271](https://github.com/aabaa/mizar-evo-base/blob/bd21a085cc78d40fa7925167b84799a43d644ae8/foundation/src/minimal_rectangle_generators.miz#L52)
  (SHA-256 `87534ec6e176eb14a17ae3679e5a8c8b351ac78dcb0d73a2708e007d063d3570`)
  supplies definitions 2–50, containment, deletion and arbitrary-subset
  minimality from 131–164, 230–250, 258–382 and 389–530 through
  [Generators](src/minimal_generator_exchange_classes.miz#L342).
  Lines 1012–1031 apply it to $S$, yielding the loss at $e$ and the old
  condition at each survivor used at 1405–1413. Lines 1241–1288 reprove
  $T\subseteq R$ and pair shape, then apply it to $T$ at 1286.
* [#286](https://github.com/aabaa/mizar-evo-base/blob/0795de5601029f2578b43353a680ba2f92fb4b66/foundation/src/minimal_rectangle_edge_exchange.miz#L91)
  (SHA-256 `89968fc88b3b6a45c95039ec2d1d3df01e3b9b11a84b628fef764ab0f8d66fc6`)
  contributes unchanged blocks 2–90, 117–785, 801–837, 838–855 and
  864–1039 beginning here at 2, 192, 1004, 1135 and 1161.
  The construction at 1136 gives $T$. The cut comparison (including
  #232 leastness) at 1190 and projection restoration at 1194–1239
  give **Same**. **Blocked** at 1291 excludes two dedicated sides.
  [Coordinate](src/minimal_generator_exchange_classes.miz#L953)
  and the reconstruction of $S$ at 1043 specialize restoration to
  the two tests at 1080 and 1116. Lines 1339–1369 combine them with
  **Same**, **Loss** and **Blocked** to derive the classes.
* [Commute](src/minimal_generator_exchange_classes.miz#L862) lets the
  #286 projection laws at 640 and 709 apply after removing $g$ (902,
  922). Apply the resulting laws to $S$ and $T$ at 1421, 1431, 1441
  and 1451. Lines 1460–1471 derive the two conflicts. Separately,
  $f\in H(S)$ supplies both old coordinates at 1056. Lines 1083 and
  1119 identify which can be freed. Removing $f$ from $T$ recovers
  $D$ at 927–950, so [NewEdge](src/minimal_generator_exchange_classes.miz#L1370)
  tests whether $f$ takes a freed coordinate. Lines 1475–1538 split the
  final universal condition into this edge and all survivors. Lines
  1539–1549 give actual minimality and minimal generation of the old cut.
