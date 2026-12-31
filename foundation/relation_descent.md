# Binary relations along a supplied map

These original Base proofs use only [relations](src/relations.miz) and
[subset](src/subset.miz). The [graph of a total function](src/relation_descent.miz#L21)
$q:A\to B$ is supplied. Surjectivity is a separate hypothesis.

## B133 · Existence and uniqueness

[SurjectiveRelationDescent](src/relation_descent.miz#L75) treats any
$R\subseteq A\times A$ and any surjective $q$. Invariance means that
if $q(x)=q(a)$ and $q(y)=q(b)$, then $xRy\iff aRb$. This is equivalent
to the existence of exactly one $S\subseteq B\times B$ such that
$xRy\iff q(x)S q(y)$ for every $x,y\in A$.

The [witness](src/relation_descent.miz#L63) is the bounded image

$$
S=\{(u,v)\in B\times B\mid
\exists a\in q^{-1}[\{u\}],\ b\in q^{-1}[\{v\}]\quad aRb\}.
$$

The fibers are separated from $A$. The product bound rules out extra
objects invisible to the edge test. The proof [takes this very set](src/relation_descent.miz#L325).
The guard $S\in\{S\}$ in the existential holds for every set. It allows
the checker to use a local witness. Competitors have only the product
bound and edge equivalence.

* Given invariance, use $x,y$ themselves for the forward edge. For the
  reverse edge, replace both witnesses by $x,y$.
* To [prove uniqueness](src/relation_descent.miz#L227), lift any two
  target points. Both candidate relations read the same edge of $R$.
  Agreement on pairs and the two product bounds give set equality.
* [Any solution forces invariance](src/relation_descent.miz#L332)
  because both source edges are tested at the same target pair.

B95 already uses this image construction for a preorder with mutual
comparison as the kernel. Here there is no order hypothesis, partition
or construction of a factor function. B110 classifies unary subsets.
Neither earlier proof is a dependency.

## B134 · Which properties descend?

[DescentLaws](src/relation_descent.miz#L416) applies to every solution
from B133. Reflexivity, symmetry and transitivity each hold on $A$
exactly when they hold on $B$. Use totality to pass to values and
surjectivity to choose representatives. For transitivity use the
same representative at the middle of both edges.

[Antisymmetry](src/relation_descent.miz#L877) of $S$ is equivalent to

$$
\forall x,y\in A,\qquad (xRy\land yRx)\Rightarrow q(x)=q(y).
$$

For example, let $q$ send two distinct points to the sole element of
$B$ and let $R=A\times A$. The target relation is antisymmetric and
the source relation fails antisymmetry.

## B135–B136 · Pullbacks and the image of the middle point

Write $F$ first and $G$ second. For $F,G\subseteq B\times B$, let
$F\circ_C G$ denote paths $uFvGw$ with $v\in C$. Write $q^*F$ for
the relation on $A$ testing $q(x)Fq(z)$.

[PullbackComposition](src/relation_descent.miz#L1054) establishes the following
pointwise identity and inclusion, at $u=q(x)$ and $w=q(z)$.

$$
(q^*F)\circ_A(q^*G)
= q^*(F\circ_{q[A]} G)
\subseteq q^*(F\circ_B G).
$$

The [two edge tests](src/relation_descent.miz#L1018) initially allow
independent values for the middle source point $y$. Single-valuedness
makes them equal, so the middle value lies in $q[A]$. Conversely,
[lift that value once](src/relation_descent.miz#L1141) and use the same
$y$ for both edges. Surjectivity gives $q[A]=B$, hence equality throughout.
[PullbackIdentity](src/relation_descent.miz#L1260) identifies the test
$q(x)=q(z)$ for the pulled diagonal with having a common output, the
kernel relation. These proofs do not use B133 or B134.

[CompositionDetectsSurjectivity](src/relation_descent.miz#L1352) assumes
$A$ has a point and composition is preserved for every pair of relations.
Fix $a\in A$ and $u=q(a)$. For arbitrary $v\in B$ the two
[bounded singleton edges](src/relation_descent.miz#L1348) are
$F=\{(u,v)\}$ and $G=\{(v,u)\}$. The target path gives a loop at $a$
in the pulled composite. Preservation produces a middle $y\in A$,
and the first singleton edge forces $q(y)=v$.

If $A=\varnothing$, all pulled relations are empty and all compositions
are preserved. Taking $B$ to be a singleton disproves the unrestricted
converse. This example explains the nonempty hypothesis in the theorem.

## Local evidence

The single locked, offline verification of the five theorems returned
exit 0 and JSON success with empty stderr. All seven input SHA-256
digests matched before and after. The recorded kernel has the six-atom
limit. The verifier emits no per-step atom counts.

| Item | Identity |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Binary SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Module SHA-256 | `5b43eab7c1770620998680c107cd4d5f463eedd2e607bf11d5eb3242fe03dc90` |

Independent finite checks used all 60 maps with carrier sizes at most
three. They covered 6,707 descent cases, 3,207 invariant cases for the
four laws, 3,857 composition cases with target size at most two, and
48 missing-point witnesses. The empty-source exception occurred for
both nonempty target sizes in the composition checks.

Local draft pending independent review. Formal #474 remains on HOLD.
All earlier STOP and NO-RETEST decisions, pins and signature stand.
