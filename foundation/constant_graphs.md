# Constant graphs and their extensions

For any set A and object b, put C = A × {b}. Use the repeated unordered
pair for the singleton. No element of A is chosen.

[ConstantGraph](src/constant_graph.miz) constructs C and tests membership
for every object, including objects without pair representations. Every
x in A has the edge (x,b). Conversely, every edge (x,y) has x in A and
y = b. These two implications give the exact key set even when A is
empty. The theorem also proves single-valuedness explicitly.

[ConstantGraphExtension](src/constant_extension.miz) proves that whenever
C ⊆ G ⊆ A × B, G is single-valued if and only if G = C. The lower bound
provides (x,b) at every key. The upper bound lets us write each member
of G as (x,y) with x in A, so single-valuedness forces y = b.
Extensionality then identifies G with C. The upper bound matters. A new
key outside A could otherwise carry another value without a collision.
When A is empty both bounds are empty, independently of B.

## Scope and provenance

These are original supporting results for the constant map in the fixed
Mizar 8.1.15 / MML 5.106.1517 inventory, rank 27
[FUNCOP_1:D2 and T7](https://github.com/aabaa/mizar-evo-mml/blob/6d00c7bc19892fb449888031d4f12c8abbd1de57/doc/design/first100/items-26-53.tsv)
(lines 279–281 and 309–317). The graph laws support future work on
RELAT_1:D1, FUNCT_1:D1 and on-domain evaluation. Neither module declares
a function type, application, an off-domain value or a finite representation.
No exact item correspondence or coverage credit is claimed.

Both proofs depend on the existing [pair and product declarations](src/relations.miz)
and their treatment by the processor. The extension proof also uses
[subset](src/subset.miz), [membership agreement](src/membership_agreement.miz)
and [extensionality](src/extensionality.miz). Its private predicate
abbreviates the displayed condition on two edges. Constructor admission
and independent certification remain open.
