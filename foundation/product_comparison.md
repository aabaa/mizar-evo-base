# Comparing Cartesian products

[CartesianProductComparison](src/product_comparison.miz#L10) is an original
Base result (Y01). Let $P=A\times B$ and $Q=C\times D$. All four factors
are arbitrary sets. Proper containment means inclusion and inequality.

| Comparison | If $P$ is nonempty | If $P$ is empty |
| --- | --- | --- |
| $P\subseteq Q$ | $A\subseteq C$ and $B\subseteq D$ | Always |
| $P=Q$ | $A=C$ and $B=D$ | $C=\varnothing$ or $D=\varnothing$ |
| $P\subsetneq Q$ | Both inclusions hold and at least one is strict | Both $C$ and $D$ are nonempty |

Each entry is necessary and sufficient. The source is empty exactly when
$A$ or $B$ is empty. For example, $\{a\}\times\varnothing$ equals
$\varnothing\times\{b\}$ even though $\{a\}$ is not included in
$\varnothing$. Enlarging the target to $\{b\}\times\{b\}$ for $a\ne b$
makes containment proper while the first inclusion still fails.

The proof uses [Base pairs and products](src/relations.miz) and
[subset membership](src/subset.miz). For a nonempty source, fix a member
of $B$ and vary the first coordinate to get $A\subseteq C$. Fix a member
of $A$ to get $B\subseteq D$. Conversely, decompose each source member
and assemble the same pair in the target. Applying the comparison in both
directions gives the equality test. The proof derives every witness it
uses, including nonemptiness of the target when the products agree and
the source is nonempty.

## Overlap with local results

The local screen included 557 distinct theorem statements, including
stopped drafts. The closest results overlap with parts of the proof.

- CartesianProductMonotonicity gives the sufficient condition for inclusion.
  CartesianProductFactorRecovery starts from equality of inhabited products.
  Together with CartesianProductIntersection these also give an indirect
  route to reflection by intersecting the two products and recovering the
  factors. Y01 gives the direct inclusion equivalence and classifies strict
  containment and the empty cases together.
- The stopped RelationProductBounds uses a supplied domain of an arbitrary
  relation and compares its projections with a bounding rectangle. Y01
  uses the actual factors of a full product. It needs no domain law.
- B76, B79, B80, B81 and B82 concern the three-corner property of relations
  under row comparison, composition, restriction, set operations and a
  coordinatewise relation product. B137 tests for a shared middle coordinate
  in a composition. M13 identifies a product-order interval. None gives the
  two-rectangle comparison above.

## Local evidence

One scoped verification of the new module with its two imports passed
on Base `966bd35` with the fixed six-atom processor `b909a5f`,
`--locked --offline`, exit 0 and `success=true`. The seven input hashes
were unchanged. This is local comparison evidence only. The six-atom
limit was checked in the recorded processor source. The command emits
an aggregate result without a per-step trace.

A separate finite check covered all 65,536 quadruples of subsets of a
four-element set. Of 7,936 empty-source cases, 5,600 satisfied product
inclusion while at least one factor inclusion failed.
