# Finite graphs over natural ordinals

Base [#48](https://github.com/aabaa/mizar-evo-base/pull/48) at
`780fddaaebe3eab22bb93d4ecce8618b9e29249a` is the parent.
Its [source index and stop boundaries](finite_enumeration.md) stand.
The [staging decision][stage], [TG correction][tg], [namespace][ns]
and [five adopted X-REL definitions][rel] govern this candidate.
Only `core` is implicit. The package, lock, [TG context](interface.json)
and [relation inventory](relations.json) are unchanged.
There is no new functor, registration, type coercion or executable binding.

## One owner per definition

| Layer | Source and interface |
| --- | --- |
| X-NUM | [base.ordinals](src/ordinals.miz) uses [base.subset](src/subset.miz) and ordinary `{}` for zero. Both endpoints of `ordinal_successor(n,m)` must be natural. Its all-object law adjoins n to n. |
| X-REL | [base.graphs](src/graphs.miz) imports [base.relations](src/relations.miz). `graph_domain(R,D)` tests every object against existence of a value. `graph_range` and both pair constructors retain their original owners. `set_rows` excludes junk and requires set coordinates. `single_valued` compares every pair of values at each object key. |
| X-DATA | [base.finite](src/finite.miz) combines the two. `finite_sequence(R,A,n)` has exact domain n, range within A. `finite_listing` requires set members of A and range equality. `finite_set(A)` hides both listing and length. `enumerates` requires equal values at indices in n to imply equal indices. `cardinal_witness(A,n)` requires finiteness and an enumeration at n. |

`graph_update(R,k,v,U)` specifies every object in U. It inserts the pair
(k,v) and retains precisely those members of R that cannot be written
(k,w) for a set w. Even a nonpair survives on unrestricted input.
Neither this test nor the domain test supplies an output set.

The [2025 guard][old] gives a maximum for each inhabited subset. The
[2026 semantic target][nat] explicitly requires set witnesses for all
members, transitivity of n and its members, irreflexivity of each member,
linearity, and a least **and** greatest member for every subset unequal
to zero. These are different source obligations. A TG reconciliation
would need same-value set witnesses, extensionality for nonemptiness,
regularity on singletons to exclude self-membership and regularity on
each nonempty subset to find a member disjoint from it. Linearity then
makes that member least. No such reconciliation is used here. The
[historical transport][pin] remains a distinct 2025 owner.

For distinct a,b, both [a,b] and [b,a] enumerate the same set. Both
[a] and [a,a] list {a}, but the latter fails injectivity. A graph with
a missing key, an extra key, conflicting values or a nonpair fails even
the sequence test. A sequence into A can omit an element of A.

## What the bounded comparisons establish

* [OrdinalEndpoints](src/ordinal_endpoints.miz) derives naturality of
  zero. Two supplied successors coincide by extensionality. The predecessor
  belongs to and is included in the successor and is irreflexive.
* [GraphCoordinates](src/graph_coordinates.miz) checks pair injectivity
  on objects. For set rows and an exact domain, any observed edge gives
  domain and range membership and equal set coordinates realizing the edge.
* [EnumerationWitness](src/enumeration_witness.miz) derives naturality,
  a cardinal witness and exact all-object coverage with the index in n.
  The singleton guard retains that very index when opening the range witness.
* [EmptyEnumeration](src/empty_enumeration.miz) cites OrdinalEndpoints.
  The empty graph enumerates the empty set at zero. Every listing of
  the empty set has empty graph and length zero.
* [EmptyCardinal](src/empty_cardinal.miz) cites EmptyEnumeration.
  It establishes finiteness, a natural witness and the exact result
  among **all sets** m at this input.

## Remaining proof obligations and next client

1. **Base.** Construct the successor by Pair and Union and prove natural
   closure, including both extrema. Prove that members are natural and
   obtain predecessor decomposition for nonzero lengths. For induction
   on a supplied failure set D inside n, a least i in nonempty D cannot
   have an earlier j in D. Equality would give i in i, and i in j in i
   would do the same by transitivity. This argument still needs a checked
   derivation and each application needs its actual failure set.
2. **Base.** Construct the domain by filtering the double union of R.
   Construct the retained rows by Separation on R, then adjoin the new
   pair. Justify Separation by functional Replacement as in the existing
   basis. Check uniqueness, overwrite reads, preservation of set rows and
   functionality, and the new domain and range. Appending a fresh value
   at n must preserve distinctness and extend coverage.
3. **Formal client only.** Follow the [prefix client][client]. Prove
   `{} = fol_zero`, subset, set-member, transitivity, natural and successor
   equivalences. Identify the existing ordered pair with [FolPairDef][pair]
   on sets via symmetry of the outer unordered pair and the singleton
   law. Compare the exact update with [TrcPutDef][put]. No correspondence
   theorem has been imported or assumed.
4. For natural n, prove that set rows, single-valuedness and exact domain
   n are equivalent to `fol_graph(R,n)`. Forward, use GraphCoordinates on
   each object read, including the witnesses of totality. Reverse, use
   row closure and pair injectivity to recover both coordinates of every
   object read, then apply set-key functionality and totality. Prove
   `finite_listing(R,A,n)` iff A has set members, R is a Formal sequence
   at n and its set-valued reads cover exactly A. Recover object range
   equality in both directions using the set witnesses. Hide R,n for
   [FolFiniteDef][nat]. Add index uniqueness for
   [lib_enumerates(R,n,A)][lib], observing the argument order.
5. Transport the **statements** of [#174 existence][exists] and
   [length uniqueness][unique] through those equivalences in the client.
   A Base proof still needs repeat-skipping packing, the injective prefix
   invariant, common-value cancellation and least-failure rigidity.
   Cancellation moves the last value to the removed position and reads
   only the shortened prefix. Rows outside it can remain.
6. Relate `cardinal_witness(A,n)` to [EcSizeWitnessDef][witness]. The
   open general [#175 contract][size] for finite A asks for a natural n
   with that witness and, for every set m, `cardinal_witness(A,m) iff m = n`.
   Existence comes from packing and uniqueness compares lengths of two
   hidden graphs. There is no choice of graph or size on arbitrary input.

## Evidence and stops

Isolated 2026 source closures, Processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55`, existing cargo-mizar
SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.
Offline locked check on CPU 6, 55 CPU seconds, 59 wall seconds and
2 GiB address space per invocation. Frozen theorem bytes compared before
each run. All stderr streams empty. U denotes `kernel.theorem.unproved`,
S denotes `subset.source.unsupported_or_inconsistent`, C denotes
`expected one Mizar source closure`. Each refusal exited 1, each pass 0.

| Target | Attempts in order | Last wall s | Last peak KiB |
| --- | --- | ---: | ---: |
| GraphOverwrite | C, U, U · STOP | 0.43 | 35,648 |
| OrdinalEndpoints | U, S, pass | 0.44 | 35,464 |
| OrdinalDescent | U, U · STOP | 0.42 | 35,460 |
| EnumerationWitness | U, pass | 0.81 | 35,460 |
| EmptyEnumeration | pass | 0.97 | 35,648 |
| GraphCoordinates | U, pass | 0.49 | 35,644 |
| EmptyCardinal | pass | 1.26 | 38,556 |

The first closure included an unused disconnected subset module.
One disk preflight stopped before invocation. Later comparisons used
the comparator volume. No stopped proof is in the packet. No replay of
the older finite/cardinal screen, standalone injection bound or earlier
Base goals. These are local comparisons only. Declaration admission,
official review, release evidence and dependency selection remain separate.

[stage]: https://github.com/aabaa/mizar-evo-base/issues/1#issuecomment-7648567665
[tg]: https://github.com/aabaa/mizar-evo-base/issues/1#issuecomment-7649612108
[ns]: https://github.com/aabaa/mizar-evo/issues/62#issuecomment-7697097525
[rel]: https://github.com/aabaa/mizar-evo-base/issues/1#issuecomment-7797943896
[old]: https://github.com/aabaa/mizar-evo-base/blob/d5b7216fceffc8c48957013c207cd7655de3b202/foundation/src/numeric.miz#L9-L24
[pin]: https://github.com/aabaa/mizar-evo/blob/b909a5faba5cb31877c17e0d6f6359db3972eb55/tests/fixtures/x-data/pin.json
[nat]: https://github.com/aabaa/mizar-evo-formal/blob/16c7052842720861ab9cdfeac1e8bb76d12b6ae8/formal/fol/syntax.miz#L172-L244
[pair]: https://github.com/aabaa/mizar-evo-formal/blob/16c7052842720861ab9cdfeac1e8bb76d12b6ae8/formal/fol/syntax.miz#L24-L27
[put]: https://github.com/aabaa/mizar-evo-formal/blob/8ae8d95d0d2fd87d05fe45d03cfc6fa0c86fdd52/tracer/values.miz#L53-L63
[client]: https://github.com/aabaa/mizar-evo-formal/blob/16c7052842720861ab9cdfeac1e8bb76d12b6ae8/formal/foundation/base_prefix.miz#L1-L12
[lib]: https://github.com/aabaa/mizar-evo-formal/blob/16c7052842720861ab9cdfeac1e8bb76d12b6ae8/formal/foundation/collections.miz#L68-L76
[exists]: https://github.com/aabaa/mizar-evo-formal/blob/16c7052842720861ab9cdfeac1e8bb76d12b6ae8/checker/rup_transition.miz#L10456-L10502
[unique]: https://github.com/aabaa/mizar-evo-formal/blob/16c7052842720861ab9cdfeac1e8bb76d12b6ae8/checker/rup_transition.miz#L10405-L10445
[witness]: https://github.com/aabaa/mizar-evo-formal/blob/8ae8d95d0d2fd87d05fe45d03cfc6fa0c86fdd52/checker/rup_transition.miz#L6957-L6961
[size]: https://github.com/aabaa/mizar-evo-formal/blob/8ae8d95d0d2fd87d05fe45d03cfc6fa0c86fdd52/checker/rup_transition.miz#L10504-L10627
