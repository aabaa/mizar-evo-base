# Recovering a bijection from the repetitions in two listings

Hand proof on Base #58 (`bbc22dba16e29bf830665d7febf0066c70301a39`).
No machine comparison or admission is claimed.

Fix sets R, A, n with [`finite_listing(R,A,n)`](src/finite.miz) and
let B be any set. **Bijections from A onto B correspond exactly to
listings S of B at n that repeat at the same pairs of indices as R.**
Each S determines both directions of the bijection, even when neither
listing enumerates. These graphs transport every other listing, at its
own length, and preserve and reflect `cardinal_witness` at every set k.

## Exact conditions

Write H(x,y) for `ordered_pair(x,y) in H`. The following are abbreviations
in this proof. All graphs are sets.

* A bijection H from X onto Y has [`set_rows(H)`, `graph_domain(H,X)`,
  `single_valued(H)`](src/graphs.miz), [`graph_range(H) = Y`](src/relations.miz)
  and the cancellation condition of [ComposedImageListing](src/composed_image_listing.miz#L100-L117).
  For all **sets** x,u,y with x,u ∈ X, H(x,y) and H(u,y) imply x = u.
* H carries P to Q if for all **objects** i,x,y,
  P(i,x) and Q(i,y) imply H(x,y).
* R and S agree on repetitions if for all **objects** i,j,x,u,y,v,

      R(i,x) ∧ R(j,u) ∧ S(i,y) ∧ S(j,v)  ⇒  (x = u ⇔ y = v).

For every set S with `finite_listing(S,B,n)`, agreement is equivalent
to existence of a bijection F from A onto B carrying R to S. It is
unique when it exists. Conversely, given any bijection H from A onto B,
there is exactly one S with `finite_listing(S,B,n)` such that H carries
R to S.

## Construct both graphs before testing agreement

For any set H with set rows, domain X and range Y, H ⊆ X × Y.
Indeed, split each member into a pair of sets. Its coordinates belong
to X and Y by the domain and range laws, so the member passes
[CartesianProductDef](src/relations.miz). Also, cancellation as stated
above extends to object reads. Apply [GraphCoordinates](src/graph_coordinates.miz)
to both edges, obtaining equal set representatives of the common
output and set keys in X. Cancel at those sets and substitute back.

Fix any S with `finite_listing(S,B,n)`.
Take the converse relations I and J given by [ListingInverse](src/listing_inverse.miz#L66-L74)
on (R,A,n) and (S,B,n). Thus I(x,i) iff R(i,x) and J(y,i) iff S(i,y)
on objects. Their set rows and exact projections give I ⊆ A × n and
J ⊆ B × n by the preceding argument. Neither inverse needs to be
single-valued, and neither A nor B needs to be a natural ordinal.

Take F and G from [BoundedComposition](src/bounded_composition.miz)
on (A,n,I,S) and (B,n,J,R), respectively. Substitution into its
all-object membership laws gives, for every object p,

    p ∈ F  ⇔  ∃ x,y ((∃ i (R(i,x) ∧ S(i,y))) ∧ p = ordered_pair(x,y)),
    p ∈ G  ⇔  ∃ y,x ((∃ i (S(i,y) ∧ R(i,x))) ∧ p = ordered_pair(y,x)).

All three witnesses in each line are objects. By the pair laws, F(x,y)
and G(y,x) are each equivalent to the existence of a common index i
with R(i,x) and S(i,y). In particular
F carries R to S and G carries S to R. The membership laws exclude
nonpairs. The bounds F ⊆ A × B and G ⊆ B × A give set rows since
both listings supply [set members](src/ordinals.miz) of their ranges.

For any object x ∈ A, range equality gives R(i,x) for some object i.
Then i ∈ n, so the domain of S gives S(i,y) at that very i. This
supplies F(x,y) and G(y,x). Starting with any y ∈ B gives the same
two edges by opening S first. Conversely each edge witnesses outputs
of R and S, hence x ∈ A and y ∈ B. Thus the exact domains are A and B
and the exact ranges are B and A, respectively, by extensionality.

For F(x,y) and F(x,v), open their witnesses i,j. The implication
x = u ⇒ y = v in the repetition test gives y = v. Conversely, on
the four reads of the test, if x = u then functionality of F forces
y = v. Thus this half of the test is equivalent to single-valuedness
of F. Exchanging the listings gives the reverse half exactly when G
is single-valued. Under agreement each graph therefore supplies
cancellation for the other by the pair laws.

Conversely, if any bijection H carries R to S, the four reads in the
test give H(x,y) and H(u,v). Functionality and object cancellation
give the two implications. Every F edge is an H edge. For any H(x,y),
x ∈ A supplies F(x,v) as above, so H(x,v) forces y = v. Equality of
edges gives H = F by set rows on both sides and
[SetExtensionality](src/extensionality.miz). Exchanging R and S proves
the same uniqueness for G. This argument uses no index selection.

## Transport and recover the original graph

Let H be **any** bijection from X onto Y. For arbitrary sets P,k with
`finite_listing(P,X,k)`, the row argument gives P ⊆ k × X. Apply
ComposedImageListing to (P,X,k,H), retaining its one graph Q throughout.
Substitute `graph_range(H) = Y`. We have `finite_listing(Q,Y,k)`,
Q ⊆ k × Y and the two laws below for all objects p,i,y. The witnesses
a,b,u in the membership law range over objects.

    p ∈ Q   ⇔  ∃ a,b ((∃ u (P(a,u) ∧ H(u,b))) ∧ p = ordered_pair(a,b)),
    Q(i,y)  ⇔  ∃ set x ∈ X (P(i,x) ∧ H(x,y)).

For P(i,u) and Q(i,y), the set witness equals u by functionality
of P. Hence H carries P to Q. Any other listing of Y at k carried by H
has the same reads. At a read of either listing the key belongs to k,
so take a P read and a read of the other listing there. Functionality
of H equates the outputs. Set rows and extensionality give equality of
the graphs. The same application gives `enumerates(Q,Y,k)` whenever
`enumerates(P,X,k)` holds, using precisely the set cancellation above.

Taking P = R and H any bijection from A onto B proves the converse
construction in the statement. The first part recovers H itself from
R and this Q, and constructs its reverse.

Now fix the constructed F,G for agreeing R,S. Transport any P listing
A at k along F to Q, then Q along G to T. Since F carries P to Q,
the pair laws say G carries Q to P. Uniqueness for G gives **T = P**.
Starting with any listing of B at k gives the other equality by
interchanging F and G. Thus `enumerates(P,A,k)` iff `enumerates(Q,B,k)`
by applying preservation twice. No family of chosen graphs is required.

## Consequences for the hidden witnesses

For R and S agreeing on repetitions as above and every **set** k,

    cardinal_witness(A,k)  ⇔  cardinal_witness(B,k).

Open the existential enumeration at k on either side, take its actual
transport in the indicated direction and use [EnumerationWitness](src/enumeration_witness.miz)
on the resulting enumeration. This supplies finiteness as well as the
witness. No naturality assumption on k precedes the equivalence.

In particular, for all sets A,B,n with `cardinal_witness(A,n)`,

    cardinal_witness(B,n)  ⇔  ∃ set H (H is a bijection from A onto B).

Open the enumeration of A. Given the right side, transport that enumeration
along H and use EnumerationWitness. Given the left side, open its enumeration
of B too. They agree on repetitions. Indeed each of the four object reads
has set representatives by GraphCoordinates, with its key in n. Equal
outputs in either enumeration therefore identify the indices by
EnumeratesDef, and the other listing is single-valued there. Take F
constructed from these two enumerations. The proof never picks a length
from an arbitrary listing or asserts uniqueness of lengths.

The construction joins **values at a common index**, allowing repetitions
on both sides. [Index matching](enumeration_index_match.md) joins indices
over a common value. [Equal-fiber subset transport](equal_fiber_order.md)
compares subsets. No stopped graph construction, successor, prefix or
least-occurrence result enters this argument.
