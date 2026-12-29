# Constructing the successor of a natural ordinal

Original mathematical derivation candidate on Base #57
(`e16f14b271e1f9936fd32b64dcce7f33b4466796`). Formal checking and
admission are pending.

```text
theorem NaturalSuccessorExists:
  for n being set st natural_ordinal(n) holds
    ex m being set st ordinal_successor(n,m) & greatest_member(m,n) &
      (for k being set holds (ordinal_successor(n,k) iff k = m))
```

This supplies the outer premise of [OneBasedIndex](one_based_index.md)
from the length alone. [OrdinalEndpoints](src/ordinal_endpoints.miz)
compares two supplied successors. Neither result is used below.

## Construct the set

Fix a set n satisfying [NaturalOrdinalDef](src/ordinals.miz).
Use [TG Pair and Union](interface.json#L16) to form three sets

> S = {n,n}, P = {n,S}, m = ⋃P.

For every **object** t,

> (1) t ∈ m ⇔ (t ∈ n or t = n).

Indeed, a member of P witnessing the union is either n or S, both
sets. In the second case Pair gives t = n. Conversely n witnesses the
first disjunct and S witnesses the second. Thus n ∈ m and n ⊆ m by
[SubsetDef](src/subset.miz). Also n ∉ n, since otherwise the clause
of naturality excluding self-membership of each member of n would
apply to n itself.

## Check naturality of m

1. **Set witnesses and transitivity.** For any object t ∈ m, if t ∈ n
   use `set_members(n)` from transitivity of n to obtain a set x = t.
   Otherwise n itself is the set witness by (1). For a set i ∈ m,
   either i = n or i ∈ n. In the first case i ⊆ m. In the second,
   every object in i belongs to n by transitivity and hence to m by (1).
   This proves `transitive_set(m)`.
2. **Members.** Each set i ∈ n is transitive and satisfies i ∉ i by
   naturality of n. The additional member n is transitive by the same
   hypothesis and satisfies n ∉ n as proved above.
3. **Linearity.** For sets i,j ∈ m, two old members are comparable in n.
   If i = n and j ∈ n then j ∈ i. If j = n and i ∈ n then i ∈ j.
   If both equal n then i = j.
4. **Extrema.** Fix any set A ⊆ m with A ≠ ∅. Take the set
   B = A ∩ n by [bounded Separation](interface.json#L19) on A with
   test t ∈ n. The defining law holds for every object, so B ⊆ n
   and B ⊆ A. By (1) every object of A lies in B or equals n.

   * If B = ∅, every object of A equals n. Were n absent, A would
     equal ∅ by extensionality. Thus n ∈ A and n is both least and
     greatest in A. This includes the only nonempty subset when n = ∅.
   * If B ≠ ∅, naturality of n gives sets a,b with
     `least_member(B,a)` and `greatest_member(B,b)`. Both belong to A.
     Take any set x ∈ A. If x ∈ B, minimality gives a = x or a ∈ x.
     Otherwise x = n and a ∈ n because a ∈ B. Thus a is least in A.
     If n ∈ A, then n is greatest since every set x ∈ A equals n
     or belongs to n. If n ∉ A, all objects of A belong to B, so b
     is greatest in A.

These are all four clauses of `natural_ordinal(m)`. In particular the
argument never narrows an arbitrary object to a set without a witness.

## Close the existential

The two naturality facts and (1) give `ordinal_successor(n,m)`.
Since n ∈ m and every set x ∈ m equals n or belongs to n,
`greatest_member(m,n)` holds. For any **set** k, if
`ordinal_successor(n,k)` holds then every object belongs to k exactly
when it satisfies the right side of (1). Extensionality gives k = m.
Conversely, substitute k = m into the successor just proved. Taking m
proves the statement.

The argument uses no induction, predecessor decomposition, graph, listing
or prefix selection. It leaves all earlier holds and stops in place.

## Bounded check

Starting at V₀ = ∅ and taking successive power sets, the check tested
all 65,536 inputs n ∈ V₅ against the naturality clauses. Exactly the
ordinals 0 through 4 qualified. For each of these, it tested every
k ⊆ V₄ ∪ {n}, including sets with extra members. Across 393,216
comparisons, exactly one k per n satisfied the successor predicate
and each equaled the Pair and Union construction.

For n from 0 through 12, the check also compared the construction with
the set of all preceding ordinals and tested the proposed extrema by
membership on all 16,369 nonempty subsets of m. Of these, 13 contained
only n, 8,178 omitted n and 8,178 contained n and an old member.
These are finite examples. The comparator requires Cargo metadata and
was left unrun.


## Fixed comparison evidence (limited, not formal admission)

On the exact Base #58 statement at `bbc22dba16e29bf830665d7febf0066c70301a39`,
the isolated client built the actual witness using the existing TG Pair and
Union rules and proved the unchanged quantified theorem with the fixed
`b909a5faba5cb31877c17e0d6f6359db3972eb55` comparator. The only new invocation
returned JSON command success, exit 0 and empty stderr in 0.48 wall seconds,
36,100 KiB peak RSS, under locked/offline metadata, CPU 5, 55 CPU seconds,
59 wall seconds and 2 GiB address-space limit. No retry or prior test rerun.
The independent source review checked all 46 input/provenance/output entries
and nine freeze entries; no new axiom or successor premise.

[Owner-side proof candidate](src/natural_successor.miz) differs from the
isolated client source only in the three explicit import prefixes
(`base.` to `.`). The candidate is not yet separately verified in its
owner module; the isolated comparison is not a formal admission, export,
signature, certificate, pin change or full workspace verification.
The fixed tested source SHA-256 is
`786b623429a936bb805673e6b8e997ca295d1259a949470d4629eaa79cb741f4`.
Preserved evidence archive SHA-256
`b19d74a2b6abd2b2174e52ddf9e4ec6472e6cb70c6a12ccfc644153fd6371f98`.
Prior HOLD/STOP/NO-RETEST and TG authority remain unchanged.
