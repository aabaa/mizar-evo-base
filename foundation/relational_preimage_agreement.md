# When relational preimages agree

[RelationalPreimageAgreement](src/relational_preimage_agreement.miz#L39-L48)
is an original B51 comparison on a supplied relation $R\subseteq A\times B$.
For each $U\subseteq B$, write

$$
E(U)=\{x\in A\mid \exists y\in U,\ (x,y)\in R\},\qquad
F(U)=\{x\in A\mid \forall y,\ (x,y)\in R\Rightarrow y\in U\}.
$$

The theorem says $E(U)=F(U)$ for every such $U$ exactly when $R$ is
total on $A$ and single-valued. It states equality pointwise on all
objects. The rectangle puts every hit in $A$. The explicit source guard
on $F$ excludes objects outside $A$ even when they have no successors.

## Two tests suffice

* Take $U=B$. Every row of a source point lies in $B$. Agreement therefore
  supplies an output for every source point. This step also works when
  $B$ is empty, where singleton tests alone would be vacuous.
* Given $(x,y),(x,z)\in R$, take $U=\{y\}$. The first edge witnesses
  a hit. Agreement puts $z$ in that singleton, so $z=y$.

Conversely, a hit fixes every output of its row by single-valuedness.
If the row lies in $U$ and $x\in A$, totality supplies an actual output
and it belongs to $U$. Neither direction needs a family of preimages.

## Scope of the comparison

The [Base #41 stop record](https://github.com/aabaa/mizar-evo-base/blob/b0777bd0de24597c16aad5377696bc6fb7a5f199/foundation/restricted_universal_preimage.md#comparison-and-stop)
already covers the requested disjoint parts of the symmetric difference
when its rectangle is all of $A\times B$. Its existential-only case
specifies a witness inside $U$ and one outside $U$. Its universal-only
case specifies an empty row in $A$. Both claims remain stopped and
unverified. The criterion above uses neither claim. B39 (#115) and B43
(#117) concern intersection and complement preservation. Neither proof
was imported or replayed.

The single isolated comparison passed on Base `966bd35` with processor
`b909a5f`, the unchanged six-atom limit and locked offline Cargo metadata
and verification. Inputs were six unchanged Base files and this module.
Separate finite checks covered 689 relations and 5,054 target choices
on carrier sizes zero through three. This is a local draft pending
independent review. No admission or pin change.
