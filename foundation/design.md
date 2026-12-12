# Foundation design for the first two consumers

**English canonical · Documentation only · 2026-12-12.** The [Base decision][decision]
adopts [processor #32][correction]. Every mathematical object is a set in
Tarski–Grothendieck set theory (TG). The language keeps distinct static
`object` and `set` types. One primitive predicate denotes TG membership.
Other predicates may use the same written head `in`.

This decision supersedes the conflicting M-04/M-05 provisions of
[Phase 3E §3.1][phase3e] and their consequences, including the singleton-image
proposal in the [previous draft][history]. That draft and the [original
study][study] remain historical records. The [earlier decision][owner] on
staging and Boolean declaration order stands.

The [specification baseline][spec] is `092f6fc3c688420c1fa8e80d789cb806d91ab37f`.
Its §§3.4–3.5, 3.7, 9.7–9.10, 14.2, 14.5, 14.8 and Appendix A still
contain affected rules.
Use #32 for the corrected design and retain the other requirements and
[19A decisions][decisions]. Reconcile the exact reviewed normative revision
before freezing any source contract. The [plan][plan] at
`7f5d58ad9d4c2bd4267d9b0b5d1a9e790ea7d37f` ([PR #28][review]) is review-only.
[Base at review][base] has no admitted library. All examples are **unchecked**.

## TG semantics and static typing

| Question | Foundation answer |
| --- | --- |
| What values exist? | One classical first-order TG domain with logical identity. For every value `v`, including a Structure, both `G_object(v)` and `G_set(v)` hold. This expresses the mathematical content of TARSKI_0:1 / TARSKI:1. There is no universal set of all such values. |
| What type can an occurrence use? | Resolve the declared type, actuals and view. Require an admitted static derivation at that occurrence. `set` widens to `object`. The converse needs independent typing evidence. A numeral initially has type `object`. Neither a number nor a Structure automatically widens to `set`. |
| Which relation is primitive? | Write `Mem` here for the designated `object × set → formula` root. Its interpretation is exactly `Mem(x,A) ↔ x ∈ A` in TG. Only occurrences resolved to that identity receive primitive rules. `=` is logical equality and `<>` its negation. Both remain primitive. |

The mathematical implication between guards in [Chapter 3][types] can hold
in both directions without making static signatures interchangeable. Keep
the declared direction of compatibility for formation, widening and
specificity. Neither a theorem that all objects are sets nor a local
hypothesis `R is set` supplies a registration, a type alias or a new
overload preference. A justified [`reconsider`][retype] can expose that
same value with a new static type in scope.

### Resolving membership

The [HIDDEN][hidden] declarations give the primitive operand types.
[STRUCT_0:def 5][struct0] defines another predicate through the carrier of a
1-sorted Structure. These examples in Mizar 8.1.15 / MML 5.94.1493 document
distinct identities. The target resolution rules come from #32 and the
specification. A schematic library declaration, outside the minimal X-BASE
inputs, is `pred CarrierIn: x in R means x in R.carrier;` for `x` declared
`object` and `R` declared `OneSorted` with a `set` field `carrier`. Admit
the parameters, field and noncircular definition first. The body must
resolve to `Mem` in its declaration environment. Only then expose the new
root with its guarded equivalence. Write `C₁` for this ordinary predicate
root and keep `CarrierIn` as its definition label. For admitted arguments,
`C₁(x,R) ↔ Mem(x,R.carrier)`.

1. Parse `in` in context. Predicate definitions and applications may use it.
   Binder and iteration syntax such as `for x in S processed V do` keeps its
   own role. Preserve token reservation, precedence, equality and existing
   chain restrictions. The baseline [grammar][grammar] still separates
   `builtin_pred` from `def_predicate_symbol`. Confirm the revised head,
   application and qualification productions with #32 before testing.
2. Resolve the role, lexical activation, imports and qualification. Finish
   prerequisite subterms first. Use only the [finite static closure][closure]
   for the subject and view, matching active registrations to existing
   actuals and dependencies. Never invent a witness or feed a result back
   into an operand. Keep the full candidate identity including root, complete
   instantiated actuals and ordered operand correspondence. Deduplicate only
   identical candidates. Coherent redefinitions refine the selected root.
3. Apply [§19.4][selection] to all statically viable candidates, including
   the primitive when applicable. Compare aligned declared parameters against
   every viable candidate. Among those dominating all others, apply the
   identical-signature local preference and the equally specific non-Template
   preference independently. Require one survivor common to both. Defer
   decisions that depend on pending evidence. Check the selected obligations
   afterwards. A failed proof cannot trigger another lookup. Never insert
   an implicit carrier projection. For example, if a more specific root
   wins over a general one but its domain proof fails, reject the selected
   application even if the general one would have succeeded.

Assume `x,u` have static type `object`, `A` has `set` and `R` has
`OneSorted` only. Each row changes just the indicated context. These are
expected outcomes for review, including the stage at which they apply.

| Source fragment and context | Expected result and obligation |
| --- | --- |
| `x in A` and `R in {R}`, primitive only | Both type-check as `Mem`. The first still needs a premise or proof to assert it. The second follows by the singleton law and reflexivity. |
| `x in u` or `x in R`, primitive only, even given `R is set` | Reject at static selection for lack of a set-typed right operand. No claim of mathematical non-sethood follows. `x in R.carrier` is well formed via the admitted field. |
| `x in R` with the ordinary overload visible | Select `C₁`. Unfold by `CarrierIn` to `Mem(x,R.carrier)`. Truth still needs proof. Removing the import restores the primitive-only refusal. |
| `import lib.members as M;` and a reference qualified through `M` | If the module exports that overload, restrict lookup to its visible identity. A missing or private declaration fails lookup. An alias or re-export cannot create another root. Check the exact qualified spelling against #32. |
| `reconsider S = R as set by AllSets;` then `x in S` with only the primitive in scope | Here `AllSets` stands for a visible admitted sethood justification. Prove the full target guard and retain `S = R`. The new occurrence denotes `Mem(x,R)` on the same value. It says nothing about `R.carrier`. Reject missing justification without static evidence. |
| `R = R`, `R <> R` and a hypothesis `u = A` | Reflexivity proves the first and refutes the second. Substitution in logic preserves identity. The hypothesis alone cannot make `x in u` statically viable for the primitive. |
| `x in D` for a descendant of `OneSorted` with the library root visible | Require a unique admitted same-value path for implicit use. A value-changing path needs an explicit view such as `x in (D qua OneSorted)` on a unique path. Prove the carrier correspondence for that view. |
| Two ordinary signatures `p(object)` and `p(set)` | `p(u)` has only the first candidate. For `p(A)` the second is more specific under the declared direction. Equal guard extensions never collapse the signatures. |
| `x in t` where both `set` and `OneSorted` uses of `t` are independently statically justified | With the two incomparable roots and no greatest candidate, report ambiguity. This conditional control assumes both typings. Mere sethood of `R` cannot create it. |

### Authority and minimum evidence

[TARSKI][tarski] cites TARSKI_0:1–4 for sethood, extensionality, pairing
and union (TARSKI:1–2 and defs 2, 4). Its scheme 1 states Replacement
with a functionality premise. These are reference points for the existing
TG basis. HIDDEN explicitly documents primitives outside ordinary article
verification. Neither article supplies a new axiom or a processor receipt.

- **Authority still to pin.** Identify the trusted TG presentation, exact
  axiom and scheme instances, logic and inference rules, versions and
  authorized checking route. Bind the two built-in type IDs and primitive
  predicate ID to the reviewed specification, role, arity, operand types
  and interpretation. Record source locations only for actual declarations.
  Keep exact formulas, binders, dependencies, assumptions and derivations.
  Justify predicate extensions by expansion and function definitions by
  existence and uniqueness on their domains. Formal must be able to check
  the correspondence independently of processor acceptance.
- **M-SEQ.** Establish the ordinary foundation judgments, including the
  [independent inhabitation][registration] required by typed declaration
  parameters. The empty set `e = ∅` witnesses both base types. For example,
  separate by a false condition on an existing set, using the identity
  relation restricted to that condition in Replacement. Extensionality gives
  uniqueness. The transitivity proof itself uses only logic, its hypotheses
  and the admitted subset definition.
- **A-BOOL.** Add ordinary pairing and the finite cases below, with exact
  numeral, attribute, Mode and literal evidence. Neither consumer requires
  general arithmetic, all registrations or a carrier-membership library.

### Further construction and representation laws

- Empty set, singleton and unordered pair have their ordinary TG membership
  laws (TARSKI:defs 1–2 for the nonempty cases). Extend finite enumerations
  by pairing and union. Repeated entries have no effect. For sets `A,B`,
  `⋃{A,B}` gives binary union and Separation on `A` by membership in `B`
  gives intersection. Prove membership in both directions, uniqueness by
  extensionality and the declared static result for each constructor.
- For [comprehension][sets] supply an actual set bound for each full guard
  at every admitted prefix, `∀x (Gᵢ(x) → Mem(x,Aᵢ))`. Inhabitation or
  sethood of each value supplies neither a bound nor an exact carrier.
  Start with the singleton of the empty tuple. Separate satisfying values
  from the bound and append each to its prefix. The extension set is
  independent of the chosen bound by extensionality. Use Replacement over
  prefixes and union, then filter complete tuples and take the image under
  the justified total single-valued mapper. Check scopes, dependent
  substitutions, captures, application guards and scheme premises. Thus
  `Mem(y,C) ↔ ∃x₁…xₙ (G₁ ∧ … ∧ Gₙ ∧ P ∧ y = t)`.
- For `{ x where x is object : x in A }`, require the independent outer
  set `A` and keep the primitive filter. A same-spelled overload supplies
  no such bound by itself. Under certified `Element of A` semantics,
  `A = {}` gives only the empty-set value. With a justified bound,
  `{ x where x is Element of A }` yields `{{}}`, and adding the filter
  `x in A` gives `{}`. For nonempty `A` both yield `A`.
- [Structure laws][structures] remain obligations in TG. Prove dependent
  field projections, property implementation and inherited correspondence.
  Implicit ancestor use requires a unique path with proved value identity.
  For a changing view use explicit `qua`. Forgetting constructs the ancestor
  aggregate separately. Equality of all stored fields characterizes equality
  only within the justified constructor image of the same instance.
  A descendant may have extra fields. Different types or paths alone imply
  no inequality.
- [Reflection][reflection] keeps the resolved head, ordered children,
  binders and UIDs in raw syntax. Refuse an unresolved overloaded head.
  Swapping `Mem` for `C₁` changes the code even with identical text.
  Semantic admission also fixes the represented guard `T`, interpretation
  `I` and context `G`. Prove scope, capture, coverage, functionality and
  source-to-Eval correspondence for compatible valuations. Equal raw code
  cannot transfer an incompatible interpretation or context.

## Boolean without circular typing

The [literal rules][literals] and [§13.1.4][terms] give numerals initial
type `object`. The following is a proposed proof order for
`foundation/src/truth.miz`.

1. Interpret natural numerals as ordinary finite ordinals. For the two
   required cases `z = 0 = ∅` and `o = 1 = {∅}`, check the digit value and
   each occurrence's denotation. Pairing gives `z ∈ o` and emptiness gives
   `z ∉ z`, so `z ≠ o` by substitution. These are TG formulas. A source
   occurrence such as `0 in 1` still lacks static `set` typing on the right
   under the initial numeral rules. X-NUM must extend these cases by
   `succ(n) = n ∪ {n}` and justify general numeral interpretation.
2. Pairing gives the exact membership law for `B = {0,1}`,
   `Mem(x,B) ↔ x = z ∨ x = o`. Admit the attribute on `object` using
   these equalities. Reflexivity at `z` gives the left disjunct. Apply the
   definition backwards and introduce `∃x (G_object(x) ∧ truth_value(x))`.
   Check this proof with the registration inactive. If the short `by`
   fails, try an explicit proof with `take 0;` under the same obligations.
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

**Static inspection of the baseline.** [Appendix A][grammar] admits
Boolean literal terms and requires a return RHS. The [primary-term
parser][primary] has no explicit Boolean literal arm and the [return
parser][returns] can skip its operand. This source inspection leaves actual
grammar, typing and proof acceptance open. An unsupported path stopping
early cannot satisfy an intended negative test.

### Subset transitivity

Proposed `foundation/src/subset.miz`, following [§9.1][predicate].
Distinguish the binary predicate root from its definition label. Both
refer to one declaration. Resolve both uses of `in` to the primitive in
this module. Pin those applications in the definition. A caller importing a
carrier overload cannot change the meaning of subset.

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
  `& Y c= Z` to reach a well-formed failed proof (take `X = Y = {∅}`, `Z = ∅`).
  A right operand with no admitted `set` typing fails static selection
  in the primitive-only environment. Excess complete premises trigger E0321
  before search, without pruning.
- **M1a → M1b** checks substitutions and freshness in Kernel, records dev
  trust, then checks strict closure, atomic publication and a second module's
  citation of the same theorem for a three-link inclusion chain. Recheck the
  published source and import it without redeclaration. Reject foreign
  substitutions, changed dependency identity, stale evidence and interrupted
  publication. SAT-dependent strict use needs independent evidence.
- **M-EXPORT → M1c** preserves the strict case for independent source/AST
  interpretation and reference obligations `R`. Check complete production
  coverage, `P ⇒ R` under justified common assumptions and separate validity
  of production evidence. Mutate bindings, replace a primitive root with a
  same-spelled overload, omit a row or alter evidence. Require detection of
  each change even where the original conclusion remains true.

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
A Structure's TG sethood supplies no enumeration, finite collection,
executable conversion or Rust binding. Check its recursive storage,
normalization and fixed points under the declared type. Reject substituting
a collection representation without an admitted mapping.

The [TODO][plan] and [DAG][dag] own scheduling. The five handoffs stay
unchanged.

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

### What changes on a new pin

Keep static type IDs even where TG guards coincide. Pin the reviewed #32
revision, contextual grammar, active declaration environment and effective
registrations. Carry the resolved root, complete actuals, operand map, view
and source occurrence through Core, VC, ATP, proof export and artifacts.
Keep the primitive interpretation version separate from a library predicate's
definition digest. Track these dependencies in semantic, proof and cache
keys, including Reflection code, `T/I/G` and the evidence policy where used.
Reject reuse on a changed dependency even when the printed text is unchanged.

- **X-BASE → M-SEQ and A-BOOL.** Use one Foundation pin with separate
  `subset` and `truth` inputs. A carrier overload is unnecessary for either.
  Check that both `in` occurrences in `SubsetDef` still denote `Mem`.
  Recheck ordinal, literal and mapping identities for Boolean even if
  source bytes match.
- **X-REL → M-DEF and X-NUM → A-NUM.** Inherit those primitive and numeral
  identities. Review the common pair definition once. A changed import
  resolving `in` to another predicate requires rechecking the affected
  definition and its clients. Refuse a different zero or pair identity.
- **X-DATA → A-DATA → X-STD.** Reconcile both extensions in one lock,
  including exact domains, index conventions and mappings. Reject mixed
  versions. Revalidate dependent contracts, codecs and execution evidence
  against that combined revision before Stdlib acceptance.

### Phase 5a coordination

Under [#30][recovery] the approved repairs continue independently. This
proposal changes no frozen contract, baseline failure, test expectation,
admitted source, custody input or receipt. Keep the 133-word R-WORD
reservation checks separate from new contextual predicate grammar and
source-derived controls. Preserve R-DIAG diagnostics and R-ATP reliability
tests. Review changed identity and stale-evidence cases with R-TRUST
without changing its acceptance policy or [#29's SAT direction][sat].
Keep R-ENV reproduction evidence intact. The plan pin predates #30's
addition of R-ATP to recovery. Its absence from that snapshot does not
waive the repair or its R0 gate.

Before R0, Muse must reconcile the reviewed specification and repair
commit/tree, affected tests and publication route. Any overlap requiring a
different scope, base or custody transition stays blocked pending separate
review and authorization. Retain independent reviews, approved renewal,
unfiltered full regression with real solvers and fresh signed admission
of the exact integrated commit/tree under trusted prior-main. Require
explicit owner permission for Phase 5b. Only after R0 freeze S-PKG with
Base. No direct merge or ordinary implementation follows from this note.

### Shared mathematics after X-BASE

A single `pairs` module can define the ordinary Kuratowski pair
`[a,b] = {{a},{a,b}}` (TARSKI:def 5).
For injectivity, `a` is the unique object in every member. If any other
object occurs in some member it is exactly `b`, otherwise `b = a`.
This argument needs only finite enumeration laws and equality. Whichever
extension first needs the definition supplies the common part. The other
reuses that source. Neither needs the other's relations or arithmetic.

| Handoff | Proposed modules and mathematical checks |
| --- | --- |
| X-REL | `sets`, `pairs`, `relations`, `functions`. Check empty, union and intersection, then products, graphs, domain/range, single-valuedness and application. Prove intersection projection without nonemptiness. Reject unconditional union projection. A partial function from A to B has domain within A and range within B. Prove the empty value outside the domain under §20.5.3. For `Function of A,B` require `B = ∅ ⇒ A = ∅` before claiming exact domain A. An empty result alone cannot establish domain membership. |
| X-NUM | `nat`, `integer`. Use the same finite ordinals as Boolean and extend by successor. Prove induction, recursion, exact order, arithmetic and closure. Compare negative `[0,n]` for positive n with Formal, proving disjointness and uniqueness. Embed Nat unchanged and invert only for nonnegatives. Check `rug::Integer` / GMP against mathematical values, including `2^130 + 1`, rejecting wrap and lossy conversion. |
| X-DATA | Reconcile both extensions in one Foundation revision and lock. Check `seq` as single-valued graphs on the ordinal `n` (exactly `0 ≤ i < n`) with half-open slices, `array` length including zero, pairs and tuples through 12, disjoint Option/Result cases, finite Set/Map with exact keys, bytes, scalar characters and UTF-8 strings. Check holes, None/Err, duplicate keys, Eq/Hash/Ord/Clone laws, byte lengths, borrowing and preservation of old nested values. |
| X-STD | F none, I A-DATA, V A-EVID and M1b. Verify reuse through M-DEF and M1b. Check contracts, lemmas and actual runs for sorting, searching, map, filter, fold and iterate over the combined declarations. |

## Provenance and remaining cost

- **[MML #3][mml]** owns the authentic first 100 articles and G2 ledger.
  Its [lock][lock] is Mizar 8.1.15 / MML **5.106.1517**. Preserve order,
  items, evidence and the historical [set pilot][pilot]. The asserted
  domain mismatch for TARSKI_0:1 / TARSKI:1 is superseded. Recheck case 13
  as a static refusal at a set-only interface. Retain cases 10 and 14 for
  failed proof and import reuse. The [pilot record][record] reports zero
  accepted results and zero invalid-premise rejections.
- Follow the [proposed allocation][allocation] for native work. Base aligns
  TARSKI:def 3 and XBOOLE_1:1 with the subset slice. Prove reflexivity for
  the full correspondence separately. X-REL covers XBOOLE_0:def 1–4 and
  XBOOLE_1:2,7,17,19, including the declared operation properties.
  **XBOOLE_1:23 (distributivity) stays with MML** unless a reviewed shared
  Base need emerges. No item transfers automatically.
- **[Formal #60][formal]** retains independent semantics and validation.
  Compare [FolSubsetDef][fol] with the same static signatures and primitive
  membership. Reconstruct source typing separately from evaluating TG
  guards. Check set-typed graph arguments, record laws and finite decision
  procedures. [LIB-01/v1][lib] uses MizarSystem/MML
  `047822c4d814630b28eec8ca6b455e9eb912d5ff` (**7.13.01_4.181.1147**).
  Preserve its historical targets. Prove pair, signed integer and sequence
  correspondence, including the shift to one-based FINSEQ_1 for empty
  and nonempty domains.
- Write original MIT material. Mark original lemmas and record edition,
  item, hypotheses and evidence for each reference. Exclude copied or
  translated legacy sources. Count proved Base coverage once. Keep G1–G3
  and compatible four-repository pins, including G3 prerequisite coverage.

**Re-estimate.** Retain the [plan allowances][cost]. The marginal estimates
below assume an existing authorized TG checking route and use the plan's
[large-unit proxy][method] for active hours including review and repair.
They exclude all work specific to the withdrawn representation. These
estimates do not change the schedule or authorize a new contract.

| Scope | Large units | Low / base / high hours |
| --- | ---: | ---: |
| Existing X-BASE through X-DATA source and pins, including X-BASE at 2.0 / 3.1 / 10.6 | 14 | 8.7 / 14.5 / 48.7 |
| Additional initial Base work on trusted primitive references and the ordinary empty witness | 2 | 1.3 / 2.1 / 6.3 |
| Additional initial Base proofs for finite numerals, edition correspondence, declaration admission and Boolean mapping | 4 | 2.0 / 4.2 / 12.7 |
| Later Base proofs for set constructions, dependent bounds and images, Structure laws and pilot correspondence | 4 | 2.0 / 4.2 / 12.7 |
| Separate processor contingency for local declaration checks and witness proof support if missing | 2 | 1.3 / 2.1 / 6.3 |
| Existing X-STD, separate | 12 | 6.0 / 12.6 / 38.0 |

The first two additions total **3.3 / 6.3 / 19.0 hours** beyond the
source budget, summing displayed values. They replace the previous draft's
4.7 / 9.4 / 29.6. Emptiness and ordinary pairing suffice for the two numerals.
The later estimate retains the constructor and representation proofs.
Charge only work still missing after checking overlap with processor and
Formal owners. Scope any missing trusted basis separately. Re-estimate from
the first real derivations, rejection cases and cold, warm and edited
consumer costs.

[decision]: https://github.com/aabaa/mizar-evo-base/issues/1#issuecomment-7649612108
[correction]: https://github.com/aabaa/mizar-evo/issues/32
[history]: https://github.com/aabaa/mizar-evo-base/blob/88822d861a07d76ce689100cb05bdb67c83c36ec/foundation/design.md
[retype]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en/15.statements.md#1551-type-reconsideration-reconsider
[hidden]: https://mizar.uwb.edu.pl/version/8.1.15_5.94.1493/html/hidden.html
[struct0]: https://mizar.uwb.edu.pl/version/8.1.15_5.94.1493/html/struct_0.html
[closure]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en/17.clusters_and_registrations.md#177-cluster-resolution-rules
[selection]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en/19.overload_resolution.md#194-overload-resolution-algorithm
[tarski]: https://mizar.uwb.edu.pl/version/8.1.15_5.94.1493/html/tarski.html
[reflection]: https://github.com/aabaa/mizar-evo/blob/092f6fc3c688420c1fa8e80d789cb806d91ab37f/doc/spec/en/13.term_expression.md#13111-raw-syntax-and-indexed-meaning
[recovery]: https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7649613722
[sat]: https://github.com/aabaa/mizar-evo/issues/29#issuecomment-7649613322
[allocation]: https://github.com/aabaa/mizar-evo-mml/blob/cb2acd1c73f12855a136fdf623827096799a84f4/doc/design/first100.md#L27-L33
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
[mml]: https://github.com/aabaa/mizar-evo-mml/issues/3#issuecomment-7649612512
[lock]: https://github.com/aabaa/mizar-evo-mml/blob/71bdc7d6979c9caf7163af3415418218689c31dd/provenance/mml-source.lock.json
[pilot]: https://github.com/aabaa/mizar-evo-mml/blob/71bdc7d6979c9caf7163af3415418218689c31dd/mathematics/set_theory/boolean_sets/README.md
[record]: https://github.com/aabaa/mizar-evo-mml/blob/71bdc7d6979c9caf7163af3415418218689c31dd/reports/MML-PORT-PILOT.json
[formal]: https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7649612913
[fol]: https://github.com/aabaa/mizar-evo-formal/blob/17616255f9ab56e7e230ecc6f3c26bc1ef07a215/formal/fol/syntax.miz
[lib]: https://github.com/aabaa/mizar-evo-formal/blob/17616255f9ab56e7e230ecc6f3c26bc1ef07a215/formal/foundation/README.md
[cost]: https://github.com/aabaa/mizar-evo/blob/7f5d58ad9d4c2bd4267d9b0b5d1a9e790ea7d37f/report.md#item-estimates
[method]: https://github.com/aabaa/mizar-evo/blob/7f5d58ad9d4c2bd4267d9b0b5d1a9e790ea7d37f/report.md#estimation-method-and-limits
