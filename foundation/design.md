# Foundation design for the first two consumers

**English canonical · Research proposal · 2026-12-12.** The [owner decision][owner]
accepts the staged handoffs and draft Boolean declaration order. The
[original study][study] retains source fingerprints and prior observations.
[Base at review][base] contains documentation only. The encoding, bootstrap
route and package layout need review. All source blocks are **unchecked**.
No declaration, proof, execution or coverage is claimed.

The [specification][spec] at `092f6fc3c688420c1fa8e80d789cb806d91ab37f`
controls language meaning. Read it with [Phase 3E §3.1][phase3e] and the
[19A decisions][decisions]. The [plan][plan] at
`7f5d58ad9d4c2bd4267d9b0b5d1a9e790ea7d37f` supplies the reviewed
dependencies. [PR #28][review] is review-only. Nothing here authorizes
implementation, changes the plan or establishes admission to main.

## A candidate interpretation in TG

[§3.4][types] gives one classical first-order domain with equality.
`G_object(x)` holds everywhere. A source set must have its own guard.
The following construction uses ordinary Tarski–Grothendieck (TG) formulas.
In this section braces, `∈₀` and union are **raw TG** operations. No variable
ranges over a set of all objects.

```text
s(x)         = {x}
G_set(A)     ↔ ∀u (u ∈₀ A → ∃x (u = s(x)))
Mem(x,A)     ↔ G_set(A) ∧ s(x) ∈₀ A
pack(D)      = {s(x) | x ∈₀ D}
unpack(A)    = ⋃A
```

The source `in` takes an object and a set. An unguarded right operand is
ill-typed even though the displayed TG relation has a truth value there.
Equality is logical identity throughout and `<>` its negation.

**Proof sketch.** Pairing and extensionality give unique
singletons. If `s(x) = s(y)`, membership of `x` gives `x = y`. For a raw set
`D`, Replacement gives the image `pack(D)`. Every entry is a singleton, so
`G_set(pack(D))` and `Mem(x,pack(D)) ↔ x ∈₀ D`. Union gives `unpack(A)`.
For guarded `A`, every entry containing `x` must equal `s(x)`, hence
`x ∈₀ unpack(A) ↔ Mem(x,A)`. Thus both round trips hold on their stated
domains by TG extensionality. In particular two guarded sets with the same
source members are equal. Allowing extra nonsingletons would break this last
step. For example `{∅}` and `∅` would both have no visible members.

For **any** admitted Structure value `r`, `pack({r})` contains `r` by that
same law, even without `G_set(r)`. The raw object `{∅}` fails the guard.
There is room for aggregates outside the guard, since even `{∅,s(p)}`
recovers an arbitrary payload `p` from its unique nonempty entry. This is
a capacity argument only. [§5.8][structures] still requires the actual
aggregate, projection, image, view, property and equality proofs. No
Structure tag, universal disjointness or carrier projection follows.
Reject `{} in R` for a Ring lacking set evidence.

### Bootstrap authority and minimum evidence

1. **Open owner decision.** Identify the existing trusted TG presentation,
   its versioned axiom and inference references, and the authorized means of
   checking ordinary definitional extensions and proofs against it. Decide
   whether to adopt this interpretation. Phase 3E leaves the coding open.
   A source definition using `in` to define its own underlying TG
   membership would be circular. No universe restriction is needed.
2. **Proposed route.** Foundation supplies the expanded raw formulas and
   derivations. Eliminate predicate abbreviations by expansion. For a new
   function establish existence and uniqueness first, or use its graph under
   the proven domain. Replay each derivation from the fixed basis and
   earlier checked results. Key a built-in by specification revision,
   role and arity. Link it to one versioned interpretation and retain exact
   formulas, binders, dependencies, assumptions, proofs and checking authority.
   No invented source spans or raw membership overloads. Formal must be
   able to reconstruct the interpretation independently. The basis inventory,
   admission route and evidence are missing. A source pin alone cannot enable use.
3. **M-SEQ minimum.** Admit the guard and membership definitions, their
   guarded meaning, and the empty witness `e = ∅` from TG emptiness
   (or Separation on an existing set). Vacuity gives `G_set(e)` and no
   `Mem(x,e)`. This also witnesses `object`. The definition's typed `let`
   needs this [independent inhabitation][registration]. The transitivity
   sequent itself needs no inhabitant, extensionality or set construction.
4. **A-BOOL addition.** Admit the finite cases below, their exact membership
   and uniqueness, then the numeral and Boolean bridge. Finite images here
   use empty set and pairing directly. The general image theorem need not
   be a premise of either consumer.

### Construction and correspondence beyond the minimum

These are further proof obligations before the corresponding uses. Write
`D(A) = unpack(A)` for guarded `A`. Each construction first obtains a raw
set, then packs it. The membership law supplies both directions and the
guard. Source extensionality above supplies uniqueness.

- Finite enumeration packs exactly the listed objects, ignoring repetitions.
  For larger lists use pairing and union by finite induction. Binary union
  and intersection pack `D(A) ∪ D(B)` and `D(A) ∩ D(B)`. For a family
  of sets, take the union of the image under `D` first.
- Separation packs the subset of `D(A)` satisfying the translated formula
  with its captures. Replacement packs the image under a proved total,
  single-valued relation on that domain. Each instance needs a legitimate
  TG formula, including all application guards.
- For [dependent generators][sets], start with the singleton empty tuple.
  At each admitted prefix prove a bound `G_set(A) ∧ ∀x (Gᵢ(x) → Mem(x,A))`
  for the next full guard. Inhabitation cannot supply this.
  Separate the satisfying values from its unpacked bound and append them to
  the prefix. The extension set is unique even when bounds differ, since
  each contains every satisfying value. Replacement on prefixes followed by
  union therefore needs no choice of bounds. Filter complete tuples by `P`,
  take the justified mapper image and pack. This gives exactly
  `Mem(y,C) ↔ ∃x₁…xₙ (G₁ ∧ … ∧ Gₙ ∧ P ∧ y = t)` with ordered substitutions.
  Keep the independent outer bound and filter in the single `object`
  membership form. Under the proposed certification of Element, an empty parameter
  gives the empty-set value, so identity comprehension gives `{e}` without
  the membership filter and `e` with it (source notation).
- For a pure-set comparison, try well-founded recursion
  `J(a) = pack({J(x) | x ∈₀ a})`. Establish existence on transitive closures,
  compatibility on overlaps and injectivity by rank induction and
  extensionality. Then `Mem(J(x),J(a)) ↔ x ∈₀ a`. This does not transport
  arbitrary object quantifiers onto the whole domain. For the set-operation
  pilot compare each set argument via `D` and each tested member unchanged.
  Subset, union and intersection then commute directly. Mixed roles and
  stronger theories need separate correspondence proofs.

## Boolean without circular typing

The [literal rules][literals] and [§13.1.4][terms] start numerals at
`object`. The following is a proposed interpretation and proof order for
`foundation/src/truth.miz`. Let `E(a,b) = pack({a,b})` with raw braces.
Pairing gives the raw result `{s(a),s(b)}`, and singleton injectivity gives
`Mem(x,E(a,b)) ↔ x = a ∨ x = b`. No general comprehension is needed.

1. For a digit string denoting natural number n, propose the image of its
   finite ordinal. The two closed cases need only the empty and singleton
   clauses of `J`. Zero gives `z = e`. One gives `o = E(z,z)` since the
   successor of the empty ordinal contains exactly zero. Check the lexer
   value and the translation of each occurrence to these closed TG terms
   against that interpretation. Here `o` is raw `{{∅}}`, so `Mem(z,o)`
   holds while `z ∈₀ o` and `Mem(z,z)` are false. Substitution gives `z ≠ o`.
   The later Nat construction must extend these very cases and justify the
   general numeral rule. No arithmetic or integer representation enters.
2. Set `B = E(z,o)`. Its guarded membership law is exactly the two cases
   above. Define the attribute on `object` by those same equalities.
   Reflexivity gives the left disjunct at `z`. Introduce the disjunction,
   use the admitted definition backwards and introduce the existential
   `∃x (G_object(x) ∧ truth_value(x))`. Check that proof with the
   registration inactive. If the short `by` cannot produce that proof,
   try an explicit proof with `take 0;` under the same obligations.
3. Activate only the checked, visible registration for the **full**
   normalized RHS. Then admit the parameterless Mode under [§7.8][mode].
   Its guard is `G_object(x) ∧ (x = z ∨ x = o)`, equivalent to `Mem(x,B)`.
   Thus `B` is the proposed exact carrier. A type alias would supply no
   independent mapping identity.

```mizar
definition
  let x be object;
  attr TruthValueDef: x is truth_value means x = 0 or x = 1;
end;

registration
  cluster TruthValueExists: truth_value object;
  existence by TruthValueDef;
end;

definition
  mode BooleanDef: Boolean is truth_value object;
end;
```

**Certification still needed.** [§20.5.3][cert] fixes Mizar 8.1.15 /
MML **5.94.1493**. Resolve XBOOLEAN:def 1–3 and MARGREL1:def 11–12 with
their defining proofs and numeral dependencies. Compare their zero and one
to `z,o` through the empty and singleton laws, their BOOLEAN set to `B`
and their classification to the guard above. Relate FALSE and TRUE to
those same numeral values in order. Only on that evidence link the two
reserved term identities to `false = 0` and `true = 1`, deriving each
literal guard by its own disjunct. Neither literal participates in the
registration proof. The table specifies targets. The article proofs,
transport and actual literal resolution remain unchecked.

**Smallest proposed processor scope.** With S-LOCAL resolving declarations
in order, include in A-BOOL the general case of a nonrecursive unary
attribute over an inhabited base, a closed existential registration with
an ordinary checked proof, and a parameterless attributed Mode. Require
guarded expansion, label resolution, exact registration matching and
activation only after proof. For this witness, ordinary equality,
disjunction, definition use and existential introduction suffice. Check a
renamed attribute, an absent or later registration, a weaker guard and
self-citation. Only the rename should preserve success. Resolve literals
against the certified identities. A homonymous Mode cannot stand in for
Boolean. No automatic promotion of arbitrary numeral terms follows.

Reuse that machinery in M-DEF and M-REG, which retain dependent declarations
and general registration closure. M-SEQ needs the analogous simple predicate
case. If checking is unavailable that early, hold the affected use and
review moving only the necessary local proof capability into the consuming
contract. Future publication cannot supply a premise. No new DAG edge is
assumed.

## First source observations

For the [planned pairs][pairs], append the client to its exact local
Foundation source before S-IMPORT. Preserve the prelude (no explicit
imports here), package and module context, original and appended spans,
and separate original and combined digests. Neither client is thereby
published. The observations below are **required outcomes, all pending**.

**Static check at the specification pin.** [Appendix A][grammar] admits
Boolean literal terms and requires a return RHS. The [primary-term
parser][primary] has no explicit Boolean literal arm and the [return
parser][returns] can skip its operand. This source inspection leaves actual
grammar, typing and proof acceptance open. An unsupported path stopping
early cannot satisfy an intended negative test.

### Subset transitivity

Proposed `foundation/src/subset.miz`, following [§9.1][predicate].
Distinguish the binary predicate root from its definition label. Both
refer to one declaration.

```mizar
definition
  let X, Y be set;
  pred SubsetDef: X c= Y means
    for x being object st x in X holds x in Y;
end;
```

```mizar
theorem SubsetTrans:
  for X, Y, Z being set st X c= Y & Y c= Z holds X c= Z
  by SubsetDef;
```

Under `G_set(X) ∧ G_set(Y)`, the only defining equivalence is
`C(X,Y) ↔ ∀x ((G_object(x) ∧ Mem(x,X)) → Mem(x,Y))`.
For arbitrary `x` in `X`, unfold twice to reach `Y` then `Z`.
Generalize and fold for `X,Z`.

- **M-SEQ** sends exactly the authorized background, guards, hypotheses
  and definition with the negated goal through Checker, Core and VC to real
  ATP. Retain binders, occurrences, origin and polarity. Delete only
  `& Y c= Z` to reach a well-formed failed proof (take `X = Y = o`, `Z = e`).
  An invalid right operand of `in` should fail typing instead. Excess complete
  premises trigger E0321 before search, without pruning.
- **M1a → M1b** checks substitutions and freshness in Kernel, records dev
  trust, then checks strict closure, atomic publication and a second module's
  citation of the same theorem for a three-link inclusion chain. Recheck the
  published source and import it without redeclaration. Reject foreign
  substitutions, changed dependency identity, stale evidence and interrupted
  publication. SAT-dependent strict use needs independent evidence.
- **M-EXPORT → M1c** preserves the strict case for independent source/AST
  interpretation and reference obligations `R`. Check complete production
  coverage, `P ⇒ R` under justified common assumptions and separate validity
  of production evidence. Mutate bindings, omit a row or alter evidence.

### Boolean identity

```mizar
definition
  let b be Boolean;
  terminating algorithm IdentityBool: identity_bool(b) -> Boolean
    ensures result = b
  do
    return b;
  end;
end;
```

- **A-BOOL** also tries a rename and a distinct variant using
  `if b do return true; else return false; end;`. Test `b` once against
  true in this executable condition. A bare Boolean term is no mathematical
  proposition. Check the typed mandatory-result CFG and inherited P6 rule.
  Reject bare return, void, fallthrough, missing branch results and executable
  Pick. Preserve proof-only choice.
- **[E2 and E4][logic]** apply to every normalized guarded input. E2 requires
  each actual normal result `r` to satisfy the complete guard and `r = b`.
  Two true branches violate it at false. For E4 give an initial state and
  a maximal path. Show progress to Return by read and return, or by one
  exhaustive test and the selected return. Every permitted maximal path
  must finish normally, including mandatory checks. Empty execution relations,
  stuck states and divergent alternatives fail. Together these guarantees
  give a guarded existential with the same `r`. Assume neither E1 nor general
  uniqueness. The Algorithm name is unavailable as a mathematical function.
- **Representation and A1a.** Foundation proposes identity storage on the
  guard (hence idempotent), valid Rust `bool` values only, with
  `α(false) = z` and `α(true) = o`. Distinctness gives injectivity and the
  guard gives surjectivity. Check both inverse round trips, equality, branch
  choice, copies and returns, including decoding. Observe false → false and
  true → true for each generated Rust variant via ordinary host API and
  isolated runner. Check literal encodings separately since a reversed
  codec can pass identity.
  Reject changed targets, tampered handles and missing output. Distinguish
  panic, timeout and interruption from values. This supplies no E5.
- **A1b** adds `by computation(identity_bool(true), evidence: true)` and
  its false counterpart. A separate Kernel check of E5 binds the exact
  occurrence, input, context, rule versions, transitions, child results,
  mandatory checks and return. Reject swaps at equal inputs, mutations and
  incomplete runs. Use applicable T1–T8 rules to import the whole guarded E2
  clause. Confirm its use in the theorem and dependency on reload. Reflexivity,
  logs and reruns cannot establish that use. Broader cases stay with A-EVID.

## Staged handoffs

**Approved direction.** Two Cargo packages, Stdlib → Foundation only.
Neither depends on MML or Formal. Foundation owns the mathematical
declarations and their standard representations. Stdlib supplies Algorithms,
contracts, supporting lemmas and thin adapters over those identities.
Pure mathematical verification needs no Rust compilation.

**Example layout.** One workspace and lock, `foundation/` (`evo_foundation`)
and `stdlib/` (`evo_stdlib`), each with `Cargo.toml` and `src/`. Use narrow
[imports][modules] such as `evo_foundation.subset`. Cargo features affect
native availability only. Under [§23.0][packages] bind only unique bodyless
Algorithms. Executing a mathematical functor needs a justified `impl`.
Retain read/move, value preservation, safety, lifetime and effect checks.

The [TODO][plan] and [DAG][dag] own scheduling. R0 still requires reviewed
recovery, unfiltered full success with real solver jobs, independent checks,
prior-main admission with fresh signed evidence for the exact integration
commit/tree and separate owner permission for Phase 5b. Only then freeze
S-PKG with Base. Keep sealed custody and recovery resources separate.

| Supplier | Supplier F | Supplier I | Consumer | Consumer F | Consumer I | Consumer V |
| --- | --- | --- | --- | --- | --- | --- |
| X-BASE | S-PKG | R0 | M-SEQ | X-BASE | S-LOCAL X-BASE | - |
| X-BASE | S-PKG | R0 | A-BOOL | X-BASE | S-LOCAL X-BASE | - |
| X-REL | - | X-BASE | M-DEF | X-REL | M-ACT M1a X-REL | - |
| X-NUM | - | X-BASE | A-NUM | X-NUM | A-MAP X-NUM | - |
| X-DATA | - | X-REL X-NUM | A-DATA | X-DATA | A-NUM A-STATE X-DATA | - |

For **each** consumer, F requires the reviewed declaration contract and
exact pin before freeze. I requires matching, locally accepted inputs
before implementation. Inherit the interface contracts and final checks
of I inputs. V adds final verification inputs only.

- Pin the Base commit, official Cargo metadata, package/version/source, lock,
  toolchain, module path, prelude and exact bytes with SHA-256. Compare
  declaration keys, spans, roles, arities, full guards, defining formulas,
  dependencies, interpretation, assumption and evidence records. Keep
  runtime mappings, features, target, bindings and executable digests
  separately traceable. A contract-only import need not load native code.
- Test coexistence of versions and aliases. Reject missing, duplicate,
  stale or same-name foreign bindings, old locks and incompatible toolchains.
  Compare inherited identities across
  both extensions before combining. On drift stop affected use, retain old
  records, review the difference, repin and rerun affected positive and
  negative consumers downstream. Never relabel evidence. Native changes
  invalidate dependent computations. Reuse independent proofs only after
  checking semantics, dependencies, provenance and policy.

### Shared mathematics after X-BASE

A single `pairs` module can define `[a,b] = {{a},{a,b}}` in **source** sets.
For injectivity, `a` is the unique object in every member. If any other
object occurs in some member it is exactly `b`, otherwise `b = a`.
This argument needs only finite enumeration laws and equality. Whichever
extension first needs the definition supplies the common part. The other
reuses that source. Neither needs the other's relations or arithmetic.

| Handoff | Proposed modules and mathematical checks |
| --- | --- |
| X-REL | `sets`, `pairs`, `relations`, `functions`. Check empty, union and intersection, then products, graphs, domain/range, single-valuedness and application. Prove intersection projection without nonemptiness. Reject unconditional union projection. A partial function from A to B has domain within A and range within B. For `Function of A,B` require `B = ∅ ⇒ A = ∅` before claiming exact domain A. An empty result alone cannot establish domain membership. |
| X-NUM | `nat`, `integer`. Extend the same ordinals by successor. Prove induction, recursion, exact order, arithmetic and closure. Compare negative `[0,n]` for positive n with Formal, proving disjointness and uniqueness. Embed Nat unchanged and invert only for nonnegatives. Check `rug::Integer` / GMP against mathematical values, including `2^130 + 1`, rejecting wrap and lossy conversion. |
| X-DATA | Reconcile both extensions in one Foundation revision and lock. Check `seq` as graphs on exactly `0 ≤ i < n` with half-open slices, `array` length including zero, pairs and tuples through 12, disjoint Option/Result cases, finite Set/Map with exact keys, bytes, scalar characters and UTF-8 strings. Check holes, None/Err, duplicate keys, Eq/Hash/Ord/Clone laws, byte lengths, borrowing and preservation of old nested values. |
| X-STD | F none, I A-DATA, V A-EVID and M1b. Verify reuse through M-DEF and M1b. Check contracts, lemmas and actual runs for sorting, searching, map, filter, fold and iterate over the combined declarations. |

## Provenance and remaining cost

- **[MML #3][mml]** owns the ordered first 100 articles and G2 ledger.
  Its [lock][lock] is Mizar 8.1.15 / MML **5.106.1517**, separate from
  §20.5.3. The [set pilot][pilot] concerns set operations. Map TARSKI:def 3
  and XBOOLE_1:1 to the subset slice, XBOOLE_0:def 1–4 and
  XBOOLE_1:2,7,17,19,23 to X-REL. Reuse cases 10, 13 and 14. Do not
  transfer TARSKI_0:1 (every object a set). The [pilot][record] stopped
  at prerequisites with zero accepted results and zero invalid-premise
  rejections.
- **[Formal #60][formal]** retains independent semantics and validation.
  Compare [FolSubsetDef][fol] under the same guards and membership. Check
  set-only graphs as restrictions. [LIB-01/v1][lib] uses MizarSystem/MML
  `047822c4d814630b28eec8ca6b455e9eb912d5ff` (**7.13.01_4.181.1147**).
  Its draft pairs, signed integers and zero-based sequences need proofs,
  including the shift to one-based FINSEQ_1 for empty and nonempty domains.
- Write original MIT material, marking original lemmas and recording edition,
  item, hypotheses and evidence for each reference. Exclude copied or
  translated legacy sources. Count proved Base coverage once. Keep G1–G3
  and compatible four-repository pins, including G3 prerequisite coverage.

**Re-estimate.** The [plan's allowance][cost] covers source alignment and
pins. It looks too small for the missing proof families. These are marginal
active hours (low / base / high) using its large-unit review and repair
[proxy][method]. They assume a usable TG proof route. They are neither
measurements nor new scheduling rows.

| Scope | Large units | Hours |
| --- | ---: | ---: |
| Existing X-BASE through X-DATA, including X-BASE at 2.0 / 3.1 / 10.6 | 14 | 8.7 / 14.5 / 48.7 |
| Extra Base work on basis references, coding laws, empty witness and primitive correspondence | 4 | 2.0 / 4.2 / 12.7 |
| Extra Base work on finite constructors, numerals, edition correspondence, declaration proofs and Boolean mapping | 5 | 2.7 / 5.2 / 16.9 |
| Later Base proofs for general images, separation, generators, relative interpretation, structures and pilot transfer | 6 | 3.3 / 6.3 / 19.0 |
| Separate processor contingency for local declaration checks and witness proof support if missing | 2 | 1.3 / 2.1 / 6.3 |
| Existing X-STD, separate | 12 | 6.0 / 12.6 / 38.0 |

The first two additions total **4.7 / 9.4 / 29.6** beyond the source
budget, summing displayed estimates. Charge only missing work after
checking overlap with processor and Formal owners. A missing trusted
basis or new proof infrastructure requires fresh scoping. Re-estimate
from the first real derivations, proof lengths, rejection cases and
cold, warm and edited consumer costs.

[owner]: https://github.com/aabaa/mizar-evo-base/issues/1#issuecomment-7648567665
[study]: https://github.com/aabaa/mizar-evo-base/issues/1#issuecomment-7648165154
[base]: https://github.com/aabaa/mizar-evo-base/blob/65c5d3ee4e222708cb98bb49598f79ff61a2abf6/README.md
[spec]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en/00.index.md
[phase3e]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/design/spec_phase3e_review_resolution.md#31-tg-and-source-setmembership-m-04-m-05
[decisions]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/design/spec_phase4_19a_decisions.md
[plan]: https://github.com/aabaa/mizar-evo/blob/7f5d58ad9d4c2bd4267d9b0b5d1a9e790ea7d37f/doc/design/todo.md#ready-order
[review]: https://github.com/aabaa/mizar-evo/pull/28
[types]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en/03.type_system.md#34-built-in-types
[structures]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en/05.structures.md#58-logic-encoding-details
[registration]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en/17.clusters_and_registrations.md#1734-inhabitation-evidence-and-existential-registrations
[sets]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en/13.term_expression.md#134-set-expressions
[literals]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en/02.lexical_structure.md#27-numerals-and-literals
[terms]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en/13.term_expression.md#1314-numerals
[mode]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en/07.modes.md#78-correctness-conditions
[cert]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en/20.algorithm_and_verification.md#library-certification
[grammar]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en/appendix_a.grammar_summary.md
[primary]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/crates/mizar-parser/src/module.rs#L11858-L11891
[returns]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/crates/mizar-parser/src/module.rs#L6388-L6418
[pairs]: https://github.com/aabaa/mizar-evo/blob/7f5d58ad9d4c2bd4267d9b0b5d1a9e790ea7d37f/doc/design/todo.md#first-source-pairs-to-freeze
[predicate]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en/09.predicates.md#91-overview-and-syntax
[logic]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en/20.algorithm_and_verification.md#2013-logical-encoding
[modules]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en/12.modules_and_namespaces.md#122-repository-layout-and-naming
[packages]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en/23.package_management_and_build_system.md#230-rust-ecosystem-integration
[dag]: https://github.com/aabaa/mizar-evo/blob/7f5d58ad9d4c2bd4267d9b0b5d1a9e790ea7d37f/doc/design/phase4/dag.tsv
[mml]: https://github.com/aabaa/mizar-evo-mml/issues/3
[lock]: https://github.com/aabaa/mizar-evo-mml/blob/71bdc7d6979c9caf7163af3415418218689c31dd/provenance/mml-source.lock.json
[pilot]: https://github.com/aabaa/mizar-evo-mml/blob/71bdc7d6979c9caf7163af3415418218689c31dd/mathematics/set_theory/boolean_sets/README.md
[record]: https://github.com/aabaa/mizar-evo-mml/blob/71bdc7d6979c9caf7163af3415418218689c31dd/reports/MML-PORT-PILOT.json
[formal]: https://github.com/aabaa/mizar-evo-formal/issues/60
[fol]: https://github.com/aabaa/mizar-evo-formal/blob/17616255f9ab56e7e230ecc6f3c26bc1ef07a215/formal/fol/syntax.miz
[lib]: https://github.com/aabaa/mizar-evo-formal/blob/17616255f9ab56e7e230ecc6f3c26bc1ef07a215/formal/foundation/README.md
[cost]: https://github.com/aabaa/mizar-evo/blob/7f5d58ad9d4c2bd4267d9b0b5d1a9e790ea7d37f/report.md#item-estimates
[method]: https://github.com/aabaa/mizar-evo/blob/7f5d58ad9d4c2bd4267d9b0b5d1a9e790ea7d37f/report.md#estimation-method-and-limits
