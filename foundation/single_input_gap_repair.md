# G-C · Single inputs that repair two old gaps

[SingleInputGapRepair](src/single_input_gap_repair.miz#L72) compares
two separate edits to the same supplied domains $X,Y$. Write $xRy$ for
`ordered_pair(x,y) in R`. The [bound Q](src/single_input_gap_repair.miz#L67)
says that distinct inputs in $A$ share at most one output in $B$.
Only the candidates need to lie in $A$. The original domains may overlap.

An [old gap](src/single_input_gap_repair.miz#L15) at $y$ requires
$y\in B$, a witness $u\in X$ with $uRy$, a witness $v\in Y$ with $vRy$,
and **no** $x$ in both domains with $xRy$. In particular $u\ne v$.
Witnesses for another gap $z$ can be different.

Adding $a$ to both domains preserves both hits. To
[repair this gap](src/single_input_gap_repair.miz#L32), some $x$ must satisfy

$$
(x\in X\lor x=a)\land(x\in Y\lor x=a)\land xRy.
$$

If $x\ne a$, this would be an old common source. Thus $x=a$ and $aRy$.
Conversely, given $aRy$, take $x=a$. This [local argument](src/single_input_gap_repair.miz#L83)
works even if $a$ already belongs to one domain.

## Consequences

Suppose $a,b\in A$ each repair the old gap at $y$, independently.
Then $y$ is a shared output in $B$. If each also repairs the old gap
at $z$, [Q gives](src/single_input_gap_repair.miz#L165) $a=b\lor y=z$.

* [Two distinct old gaps](src/single_input_gap_repair.miz#L193) therefore
  admit at most one input in $A$ that repairs both. Other gaps may remain.
* [Two distinct inputs](src/single_input_gap_repair.miz#L205) that each
  repair every old gap force any two old gaps to coincide. This includes
  the case of no gaps, when every input succeeds.
* [Exactly one old gap](src/single_input_gap_repair.miz#L261) requires
  an actual witness $y$ together with the at-most-one condition.
  For every $a$, complete repair is equivalent to $aRy$. Necessity tests
  the given gap. For sufficiency any old gap $z$ equals $y$, so the same
  edge supplies its repair. This equivalence holds without Q.

For example, let $X=\{p,r\}$ and $Y=\{q,s\}$ with four distinct inputs.
Let $p,q$ reach only $y$ and $r,s$ reach only $z$, where $y\ne z$.
With these four candidates and both outputs, Q holds and neither gap has
a repair in common with the other. A fifth input reaching both preserves
Q and becomes the unique joint repair. A sixth reaching both breaks Q
and both uniqueness conclusions. Restricting $B$ to $\{y\}$ instead
illustrates why a single gap may admit many repairs.

## Relation to earlier comparisons

* #154, `ImageGapEdits` at `1e8bdeb`, already gives the single-addition
  survival law. G-A/B, `GapRepair` at `5ddb06f`, characterize coverage
  and subset irredundancy of a supplied repair domain. Two successful
  singletons can each be irredundant. G-C bounds their coexistence
  using Q. The local edge argument earns no separate comparison.
* COW1/2 (`5448db9`) concern sharing triangles and clique witnesses.
  COW3 (`723f98a`) treats transitivity. COW5/6 (`c25b9ad`) use
  three-edge completion to study components. G-C needs only Q and
  the original gap witnesses. It assumes neither six-edge exclusion
  nor rectangle completion.
* OBS1–3, W11/B89 and Q-A/B remain closed. This proof uses no increment
  attribution, joint deletion, image-inclusion reflection or anchored
  clique argument. The prior statement search was local and partial.

Saved sources and outcomes were inspected without replay. No prior
comparison module was imported. All predicates use point tests on the
supplied sets. No gap set, edited domain, image or candidate set is
constructed. No dependency, axiom, kernel, TCB or pin changed.

## Local evidence

The first and only locked, offline comparison exited 0 with success,
null error and empty stderr. The seven inputs were the two manifests,
lockfile, Foundation `lib.rs`, `relations.miz`, `subset.miz` and the new
root. All input and executable hashes stayed fixed. The static check
counted 46 justifications with at most six atoms each.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Root | `ed5db6dfb8c2eb17c7a65daf9df105af67e413bbe59529235135090241e53ca8` |
| Raw stdout | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

An independent finite check enlarged both domains directly for every
relation on input and output sizes zero through three, plus size four
by two. Across 945 relations and all choices of $A,B,X,Y$, 6,324,359
cases satisfied Q. Of 50,812 eligible pairs of distinct gaps, 18,808
had no joint repair and 32,004 had one. All 157,444 one-gap candidate
tests passed before filtering by Q. Formal admission remains pending.
