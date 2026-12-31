# B95 · The partial order induced by a supplied surjection

These are original Base results. Let $P$ be a preorder on $A$ and let
$q$ be the supplied graph of a surjection from $A$ onto $B$. Assume

$$
q(x)=q(y) \iff xPy \land yPx.
$$

The target carrier and map are inputs throughout. The only imports are
the parent modules `.relations` and `.subset`.

## Bounded construction

[BoundedInducedRelation](src/preorder_induced_order.miz#L65) takes
$D=\operatorname{induced\_relation}(A,B,P,q)$. For $u,v\in B$ its law is

$$
uDv \iff \exists x,y\in A\ (q(x)=u\land q(y)=v\land xPy).
$$

In the formal definition each equation with $q$ is a graph membership.
The two public filters have independent bounds. A [fiber](src/preorder_induced_order.miz#L36)
selects elements of $A$. The [induced relation](src/preorder_induced_order.miz#L50)
selects elements of $B\times B$, excluding nonpairs and out-of-carrier
pairs. Injectivity of ordered pairs gives the displayed membership rule.
This construction works for arbitrary input sets, before any order or
map laws are assumed. It does not construct a quotient carrier or map.

## Order laws

[PreorderInducedPartialOrder](src/preorder_induced_order.miz#L93) applies
to every $D$ satisfying that bound and membership law, in particular the
witness above.

* [Representative independence](src/preorder_induced_order.miz#L141)
  follows since $q(x)=q(a)$ and $q(y)=q(b)$ give both directions of $P$
  at each endpoint. The chain $aPxPyPb$ gives $aPb$. The reverse changes
  give the converse.
* [Preservation and reflection](src/preorder_induced_order.miz#L224)
  yield $xPy\iff q(x)Dq(y)$. For preservation take $x,y$ themselves.
  For reflection open the two witnesses of the induced edge and change
  both representatives.
* [Reflexivity](src/preorder_induced_order.miz#L305) uses any preimage of
  the given point. For [transitivity](src/preorder_induced_order.miz#L332)
  choose representatives of $u,v,w$ by surjectivity. Reflect both edges
  using the same middle representative, compose in $P$, then preserve.
* For [antisymmetry](src/preorder_induced_order.miz#L424) reflect both
  directions to the same two representatives. Mutual comparison forces
  equality of their images by the other direction of the hypothesis.

All choices are local. The empty surjection gives the empty partial order.
No row inclusion, row reflection or principal downset result is used.

## Local comparison

The sole new comparison 001 used locked, offline Cargo metadata and
Mizar verification. Both exited 0 with empty stderr. Verification returned
`success=true`. The seven package files matched across the input and
post-run snapshots. The processor retains the six-atom limit. Its
identity relies on the recorded binary digest and source provenance.
There is no per-step runtime atom trace.

| Item | Identity |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Binary SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Module SHA-256 | `ff8145eade9de6acef14520c04d1f481ef30e9d33d29a1dbec4b2d0b2968ec6c` |

Independent finite checks enumerated all 390 labeled preorders on
carriers of size zero through four and paired each with all surjections
onto standard targets. Of 27,016 pairs, 6,125 satisfied the hypothesis,
including 747 noninjective maps. All passed. Negative controls covered
each missing direction of the equality condition, failure of surjectivity
and failure of transitivity.

Local draft pending independent review. No previous test replay or
change to the processor, pins or existing Base files.
