# Adding the same family to two upper-bound tests

[ExtraUpperBoundConstraints](src/extra_upper_bound_constraints.miz#L98-L111)
is an original Base candidate for
[Formal #39, N4M07](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8291936260).

Fix a partial order on $A$. The subsets $U,V,W,X$ have supplied least
upper bounds $p,q,r,s$, respectively. Let $Z$ be any subset of $A$.
Write $B_{UV}(z)$ for the test that $z$ lies in $A$ and bounds every
point in $U$ or $V$. The extended test is

$$
E_{UV}(z) = B_{UV}(z) \land (\forall x \in Z,\ x \le z).
$$

The right side uses $W,X$ in place of $U,V$. All tests are pointwise.
No union, set of bounds or least upper bound of $Z$ needs to be supplied
or constructed.

* [Preservation](src/extra_upper_bound_constraints.miz#L225-L238).
  If the original predicates agree, conjoining the same test for $Z$
  preserves agreement at every object.
* [Leastness](src/extra_upper_bound_constraints.miz#L240-L287).
  Agreement of the extended tests alone suffices. Apply it at the
  candidate $t$ to transfer the upper-bound property and at every competitor $z$ to
  transfer $t \le z$. This works in both directions even when neither
  extended family has a least upper bound.
* [Obstruction](src/extra_upper_bound_constraints.miz#L289-L323).
  Suppose the extended tests agree. At **each** $z$ where exactly one
  original test holds, the common extra test must fail. By
  [BoundFailureDef](src/extra_upper_bound_constraints.miz#L17-L22)
  this gives a point $x \in Z$ with $x \nleq z$. Incomparability suffices.
* [Recovery](src/extra_upper_bound_constraints.miz#L325-L365).
  Suppose every $x \in Z$ is below $p$ or $q$ and also below $r$ or $s$.
  The choices may vary independently with $x$. Every old bound dominates
  both representatives on its own side, hence also $x$ by transitivity.
  Each extended test therefore agrees with its original test, so agreement
  after adding $Z$ implies agreement before.

For example, on the chain $0 < 1$, take $U=V=\{0\}$ and
$W=X=Z=\{1\}$. Adding $Z$ leaves just the upper bound $1$ on both sides.
The earlier distinguishing bound $0$ fails at $1 \in Z$. This also shows
why coverage on the right alone does not suffice.

## Use of Base #201

The source is [CommonUpperBoundsOfRepresentatives at 798304d](https://github.com/aabaa/mizar-evo-base/blob/798304d3a8de1e25c24a7e21db949665db4d3545/foundation/src/common_upper_bounds.miz#L84-L93).
The seven-input comparison includes one candidate article. It imports
only relations and subset and derives the needed implications locally.

| #201 lines | N4M07 lines | Use |
| --- | --- | --- |
| 3–46, 55–67 | [3–59](src/extra_upper_bound_constraints.miz#L3-L59) | Same definitions through the union upper test, the representative pair test and equality of union tests. |
| 85–88, 94–99, 273–277 | [99–117](src/extra_upper_bound_constraints.miz#L99-L117), [217–223](src/extra_upper_bound_constraints.miz#L217-L223) | Keep the partial order, four subsets and four supplied least bounds. Add only the subset condition on $Z$. |
| 107–133, 175–182, 213–238 | [119–175](src/extra_upper_bound_constraints.miz#L119-L175) | Reuse `Restrict` and apply component leastness twice for the union-to-pair direction of `Test`. |
| 240–256 | [177–215](src/extra_upper_bound_constraints.miz#L177-L215) | Apply the two transitivity choices of `Inherit` to each added point. Use the resulting `Retain` separately at [336–361](src/extra_upper_bound_constraints.miz#L336-L361). |
| 47–53, 340–387 | [76–82](src/extra_upper_bound_constraints.miz#L76-L82), [240–287](src/extra_upper_bound_constraints.miz#L240-L287) | Specialize the leastness definition and the candidate and competitor proof to the extended tests. |
| 17–22, 142–151 | [302–322](src/extra_upper_bound_constraints.miz#L302-L322) | Use the offending point itself as the existential witness for failure on $Z$. |
