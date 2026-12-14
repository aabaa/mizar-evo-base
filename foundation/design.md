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

The [last admitted processor specification][spec] is
`092f6fc3c688420c1fa8e80d789cb806d91ab37f`. Its [type rules][types],
[predicate syntax][predicate] and [overload algorithm][selection] record
the baseline. Retain the unaffected requirements and [19A decisions][decisions].

This proposal follows the [owner-approved #33 design][approved] at
`5e1d429ed1ef6654bcad767369b020c870c42dbe`, stacked on the [#28 plan][plan]
at `7f5d58ad9d4c2bd4267d9b0b5d1a9e790ea7d37f` ([draft][review]).
Both drafts await integration and admission. The [Base review][alignment]
requests documentation alignment only. No dependency or contract pin changes.
[Base at review][base] has no admitted library. All examples are **unchecked**.

## TG semantics and static typing

| Question | Foundation answer |
| --- | --- |
| What values exist? | One classical first-order TG domain with logical identity. For every value `v`, including a Structure, both `G_object(v)` and `G_set(v)` hold. This expresses the mathematical content of TARSKI_0:1 / TARSKI:1. There is no universal set of all such values. |
| What type can an occurrence use? | Resolve the declared type, actuals and view. Require an admitted static derivation at that occurrence. `set` widens to `object`. The converse needs independent typing evidence. A numeral initially has type `object`. Neither a number nor a Structure automatically widens to `set`. |
| Which relation is primitive? | Write `Mem` here for the designated `object × set → formula` root. Its interpretation is exactly `Mem(x,A) ↔ x ∈ A` in TG. Only occurrences resolved to that identity receive primitive rules. `=` is logical equality and `<>` its negation. Both remain primitive. |

Under [#33 §3.4][radix], retain the distinct radix identities `object` and
`set` through normalization even though their TG guards coincide. Use the
declared direction for formation, widening and specificity. Neither a
theorem that all objects are sets nor a local hypothesis `R is set`
supplies a registration, a type alias or a new overload preference.
A justified [`reconsider`][retype] can expose that same value with a
new static type in scope.

### Resolving membership

**Primitive identity.** Before every module's import prelude, including
Foundation's, the language supplies the public virtual module
`core`. Its identity is
`(language edition, authenticated TG interface digest, core)`.
The [replacement TG-PIN approval](https://github.com/aabaa/mizar-evo/pull/59#issuecomment-7694594562) supersedes the historical [prelude][prelude] and [authority][authority] binding.
Authenticate its sole `in` export, the designated non-Template predicate
`core.in` of signature `object × set → formula`, against the trusted
TG basis and Foundation correspondence. Reject missing, conflicting or
stale authority. Track this semantic dependency through imports. It adds
no Cargo package, lock entry, source file or proof. `TGMembership` names
the declaration only as a `coherence with` target.

The [HIDDEN][hidden] declarations give the primitive operand types.
[STRUCT_0:def 5][struct0] defines another predicate through the carrier of a
1-sorted Structure. These examples in Mizar 8.1.15 / MML 5.94.1493 document
distinct identities. A schematic library declaration, outside the minimal X-BASE
inputs, is `pred CarrierIn: x in R means x in R.carrier;` for `x` declared
`object` and `R` declared `OneSorted` with a `set` field `carrier`. Admit
the parameters, field and noncircular definition first. The body must
resolve to `Mem` in its declaration environment. Only then expose the new
root with its guarded equivalence. Write `C₁` for this ordinary predicate
root and keep `CarrierIn` as its definition label. For admitted arguments,
`C₁(x,R) ↔ Mem(x,R.carrier)`.

1. Parse reserved `in` under the [ordinary predicate rules][chains] for
   declarations, references, Templates, argument lists and chains. Keep
   the collection delimiter in `for x in S processed V do` separate.
   Determine active roles from lexical scope and qualification. With only
   the primitive, `x in [a,b]` has a bracket term. For a Template-capable head,
   prefer a suffix that completes the syntax, even in postfix `x P[a,b]`.
   Write `x P ([a,b])` to force the term. Preserve term, functor, selector
   and grouping precedence. Reject residual ambiguity without retry by
   arity, type or proof.
2. Collect visible roots and finish prerequisite subterms first. Use only
   the [finite static closure][closure]
   for the subject and view, matching active registrations to existing
   actuals and dependencies. Never invent a witness or feed a result back
   into an operand. Keep the root, complete actual vector (explicit or
   inferred), ordered operand map and composed sign. Deduplicate only
   identical candidates, retaining every notation origin for local ties.
3. Apply [#33 §19.4][greatest] to all viable roots. The primitive competes
   as an ordinary import. Compare instantiated declared parameters in
   written operand order against every viable candidate. Reject an empty
   candidate set. Among those dominating all others, apply the
   identical-signature local preference and the equally specific non-Template
   preference independently. Require exactly one common survivor or report
   ambiguity. Defer decisions that depend on pending evidence. Check the
   selected obligations afterwards. A failed proof cannot trigger another
   lookup. Never insert an implicit carrier projection. If a more specific
   root wins but its domain proof fails, reject the selected application
   even if a more general one would have succeeded.

Assume `x,u` have static type `object`, `A` has `set` and `R` has
`OneSorted` only. Each row changes just the indicated context. These are
expected outcomes for review, including the stage at which they apply.

| Source fragment and context | Expected result and obligation |
| --- | --- |
| `x in A` and `R in {R}`, primitive only | Both type-check as `Mem`. The first still needs a premise or proof to assert it. The second follows by the singleton law and reflexivity. |
| `x in u` or `x in R`, primitive only, even given `R is set` | Reject at static selection for lack of a set-typed right operand. No claim of mathematical non-sethood follows. `x in R.carrier` is well formed via the admitted field. |
| `x in R` with the ordinary overload visible | Select `C₁`. Unfold by `CarrierIn` to `Mem(x,R.carrier)`. Truth still needs proof. Removing the import restores the primitive-only refusal. |
| `import lib.members as M;` then `x M.in R` | Restrict lookup to the public overload in that module. A missing or private declaration fails lookup. An alias or re-export cannot create another root. |
| Add local `pred LocalIn: x in A means x = A;` | The identical-signature local root wins for `x in A`. Explicit `x core.in A` selects positive `Mem(x,A)`. Qualification still rejects `x core.in R` on static grounds. |
| `import core as C;` in the prelude, then a variable named `core` in scope | The alias adds no candidate. The variable hides the original qualifier. Use `x C.in A` with fresh `C`. If `C` is hidden too, use another fresh prelude alias. Reject hidden or unresolved paths without unqualified fallback. |
| Local `antonym x in A for x core.in A;` | Keep the two signs distinct. The local notation wins the tie and `x in A` means `¬Mem(x,A)`. The qualified core application remains positive. |
| A different source root or namespace alias named `core` | Reject the collision. The virtual module has no relative paths or submodules. |
| `reconsider S = R as set by AllSets;` then `x in S` with only the primitive in scope | Here `AllSets` stands for a visible admitted sethood justification. Prove the full target guard and retain `S = R`. The new occurrence denotes `Mem(x,R)` on the same value. It says nothing about `R.carrier`. Reject missing justification without static evidence. |
| `R = R`, `R <> R` and a hypothesis `u = A` | Reflexivity proves the first and refutes the second. Substitution in logic preserves identity. The hypothesis alone cannot make `x in u` statically viable for the primitive. |
| `x in D` for a descendant of `OneSorted` with the library root visible | Require a unique admitted same-value path for implicit use. A value-changing path needs an explicit view such as `x in (D qua OneSorted)` on a unique path. Prove the carrier correspondence for that view. |
| Two ordinary signatures `p(object)` and `p(set)` | `p(u)` has only the first candidate. For `p(A)` the second is more specific under the declared direction. Equal guard extensions never collapse the signatures. |
| `x in t` where both `set` and `OneSorted` uses of `t` are independently statically justified | With the two incomparable roots and no greatest candidate, report ambiguity. This conditional control assumes both typings. Mere sethood of `R` cannot create it. |

**Aliases and refinements.** Compose [operand maps and signs][aliases]
through every reference. With `synonym A contains x for x core.in A;`
and `antonym A exclude x for A contains x;`, the written operands `A,x`
map to `x,A`. The first application denotes `Mem(x,A)`, the second its
negation. `A does not exclude x` restores the positive sign. Retain all
domain guards. Apply TG membership laws to the authenticated positive
atom on the mapped operands, preserving any surrounding negation.

A [`redefine pred`][refine] must identify one earlier application,
including its instance, map and sign. Without an explicit target label,
require unique strict sharpening. A label cannot settle a remaining map
or sign ambiguity. Prove the original conditions and guarded equivalence
to the signed application in the old signature, excluding all pending
facts. Check overlap after restoring operand order and polarity. For
example, restricting the primitive to two sets still needs coherence.
Replacing membership by equality fails at two empty sets. A refinement
adds no competing root or primitive definiens. Check each additional
property separately and retain the coherence proofs used.

**Chains.** Expand to a left-associated conjunction in source order.
Each continuation takes only the last written ordinary term of the
preceding segment, before permutation, then its own nonempty argument
list. Template actuals never supply that term. Resolve, type and admit
each link independently, including both roles of the shared term. With
sets `A,B` and primitive membership, `x in A in B` gives
`Mem(x,A) ∧ Mem(A,B)`, using `A` first as set and then as object.
`A contains x in B` expands to `x core.in A & x in B`, sharing
`x` and resolving the second head afresh. For admitted arities,
`(a,b) P (c,d) do not Q (e,f) = g` expands to
`((a,b) P (c,d) & d do not Q (e,f)) & f = g`.
`x in A in R` fails on the second link with only the primitive visible.
Segment negation affects just its application. An outer `not` negates
the whole chain. Fixed binary `=` and `<>` may participate, so
`a <> b = c` gives `a ≠ b ∧ b = c`.
No transitivity or truth follows from the syntax. Executable conditions
retain ordered short-circuiting under §20.2.1. Reject execution if the
shared occurrence and both uses of its result cannot be accounted for.

### Authority and minimum evidence

[TARSKI][tarski] cites TARSKI_0:1–4 for sethood, extensionality, pairing
and union (TARSKI:1–2 and defs 2, 4). Its scheme 1 states Replacement
with a functionality premise. These are reference points for the existing
TG basis. HIDDEN explicitly documents primitives outside ordinary article
verification. Neither article supplies a new axiom or a processor receipt.

- **Authority still to pin.** Identify the trusted TG presentation, exact
  axiom and scheme instances, logic and inference rules, versions and
  authorized checking route. Audit sethood, extensionality, pairing,
  union, regularity, Replacement and the Tarski universe axiom against
  that basis. Distinguish derived Separation, emptiness, finite ordinals
  and dependent images. Bind the two built-in type IDs and primitive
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
- In the general [comprehension][sets] construction supply a set bound for
  each full guard at every admitted prefix, `∀x (Gᵢ(x) → Mem(x,Aᵢ))`.
  Inhabitation or sethood of each value supplies neither a bound nor
  an exact carrier.
  Start with the singleton of the empty tuple. Separate satisfying values
  from the bound and append each to its prefix. The extension set is
  independent of the chosen bound by extensionality. Use Replacement over
  prefixes and union, then filter complete tuples and take the image under
  the justified total single-valued mapper. Check scopes, dependent
  substitutions, captures, application guards and scheme premises. Thus
  `Mem(y,C) ↔ ∃x₁…xₙ (G₁ ∧ … ∧ Gₙ ∧ P ∧ y = t)`.
- The [direct filter rule][bound] bounds the **filtered** generator in
  `{ x where x is object : x in A }`. Require a direct positive `Mem(x,A)`
  after mapping and sign composition, with the binder in the first slot
  and an independently admitted static set `A` free of `x`. Keep the full
  guard and filter. Thus `A contains x` can qualify. Reject `A exclude x`,
  a wrong binder, a carrier overload or a chain merely containing the
  atom as direct evidence. Require all alias and refinement guards.
- Under certified `Element of A` semantics and primitive filter resolution,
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
  Encode the ordered `&` expansion with both occurrences of each shared
  term and its binding identities.
  Swapping `Mem` for `C₁` changes the code even with identical text.
  Semantic admission also fixes the represented guard `T`, interpretation
  `I` and context `G`. Prove scope, capture, coverage, functionality and
  source-to-Eval correspondence for compatible valuations. Equal raw code
  cannot transfer an incompatible interpretation or context.

## Boolean without circular typing

The [literal rules][literals] and [§13.1.4][terms] give numerals initial
type `object`. The following is a proposed proof order for
`foundation/src/boolean.miz`.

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
contract. Future publication cannot supply a premise. This early scope
assumes no additional dependency beyond the #33 projection.

## First source observations

The [#33 source pairs][first] retain the [#28 examples][pairs]. Before
S-IMPORT append each local client to its exact Foundation source. Preserve
the implicit prelude, package and module context, original and appended
spans, and separate original and combined digests. Neither client is
thereby published. X-BASE can use a prelude with only primitive membership.
Require unique resolution and refuse unsupported competition or forms.
General overload and chain support at M-ROOT and M-PROOF need not delay
this pair or SAT-CHECK. All outcomes are **pending**.

**Static inspection of the baseline.** [Appendix A][grammar] admits
Boolean literal terms and requires a return RHS. The [primary-term
parser][primary] has no explicit Boolean literal arm and the [return
parser][returns] can skip its operand. This source inspection leaves actual
grammar, typing and proof acceptance open. An unsupported path stopping
early cannot satisfy an intended negative test.

### Subset transitivity

Only Foundation owns the proposed `foundation/src/subset.miz` definition.
Distinguish its binary predicate root from the definition label. In that
module authenticate both `in` applications as positive `core.in` with
ordered operands `(x,X)` and `(x,Y)`. Preserve the antecedent and consequent
roles in the implication. A caller's imports cannot rebind either atom.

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

- **M-SEQ** checks the local `SubsetTrans` by `SubsetDef` above.
  Send exactly the authorized background, guards, hypotheses
  and definition with the negated goal through Checker, Core and VC to real
  ATP. Retain binders, occurrences, origin and polarity. Delete only
  `& Y c= Z`, retaining all binders and the same citation. Require a
  well-formed unproved obligation (take `X = Y = {∅}`, `Z = ∅`).
  A right operand with no admitted `set` typing fails static selection
  in the primitive-only environment. Excess complete premises trigger E0321
  before search, without pruning.
- **M1a** checks quantified substitutions, freshness and equality instances
  in Kernel and records the local theorem with its development trust.
- **M1b** rechecks strict closure and atomic publication. In a second
  module, use a contract-only import of the admitted subset definition.
  Prove the **same** `SubsetTrans` above by `SubsetDef`, without redeclaring
  the definition or citing the local theorem. Repeat the missing-premise
  control. Change only the import dependency identity and reject reuse of
  the original receipt. Reject foreign substitutions, stale evidence and
  interrupted publication. Check adequate non-SAT evidence first. A
  SAT-dependent strict variant needs an independent witness.
- **M-EXPORT → M1c** uses exactly that strict importing client. Preserve
  source bytes, unresolved syntax and maps, contexts, prerequisites,
  production obligations `P` and separate validity receipts. Formal checks
  source fidelity, independently resolves and interprets the source and
  builds reference obligations `R`. Check complete coverage and `P ⇒ R`
  under justified common assumptions. Verify production validity separately.
  Detect binding or root swaps, missing or duplicate rows and altered
  evidence even where the original conclusion remains true.
- **X-MML** can additionally cite the admitted `SubsetTrans` in a
  three-link proof from `X c= Y`, `Y c= Z` and `Z c= W` to `X c= W`.
  This downstream client cannot substitute for M1b or M1c.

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

**Example layout.** One workspace and lock, `foundation/` (`base`)
and the planned Mizar-facing `std` library in `stdlib/`. Its Cargo naming remains
implementation work. Use explicit [imports][modules] such as `base.subset` or
`base.boolean`; only `core` is implicit. Cargo features affect
native availability only. Under [§23.0][packages] bind only unique bodyless
Algorithms. Executing a mathematical functor needs a justified `impl`.
Retain read/move, value preservation, safety, lifetime and effect checks.
A Structure's TG sethood supplies no enumeration, finite collection,
executable conversion or Rust binding. Check its recursive storage,
normalization and fixed points under the declared type. Reject substituting
a collection representation without an admitted mapping.

The [#28 planning DAG][dag] records the historical inputs. The table
follows the [#33 draft DAG][amended] for the same five handoffs. M-DEF
also needs S-FRONT for predicate reference syntax. This change leaves
the two early consumers' prerequisites intact.

| Supplier | Supplier F | Supplier I | Consumer | Consumer F | Consumer I | Consumer V |
| --- | --- | --- | --- | --- | --- | --- |
| X-BASE | S-PKG | R0 | M-SEQ | X-BASE | S-LOCAL X-BASE | - |
| X-BASE | S-PKG | R0 | A-BOOL | X-BASE | S-LOCAL X-BASE | - |
| X-REL | - | X-BASE | M-DEF | X-REL | M-ACT M1a X-REL S-FRONT | - |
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

At each authorized handoff check the admitted edition, TG interface,
distinct static type IDs, grammar, prelude, active declarations and
registrations. Through Core, VC, ATP, Kernel, export and reuse, bind
each segment and both source roles at every shared boundary to the
ordered expansion, notation owner, root, complete actuals, operand map,
sign, views, guards, substitutions and coherence dependencies.
Keep the primitive interpretation version separate from a library predicate's
definition digest. Track these dependencies in semantic, proof and cache
keys, including Reflection code, `T/I/G` and the evidence policy where used.
Check the [atom map and canonical CNF][evidence]. Reject reuse after
swapping a link, origin or signed mapping or changing a relied-on proof,
even if the printed goal and clauses are unchanged.

- **X-BASE → M-SEQ and A-BOOL.** Use one Foundation pin with separate
  `subset` and `boolean` inputs. A carrier overload is unnecessary for either.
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

Under [#30][recovery] and its [coordination update][coordination] the
approved repairs continue independently. This proposal changes no
frozen contract, baseline failure, test expectation,
admitted source, custody input or receipt. Keep the 133-word R-WORD
reservation checks separate from new contextual predicate grammar and
source-derived controls. Preserve R-DIAG diagnostics and R-ATP reliability
tests. Review changed identity and stale-evidence cases with R-TRUST
without changing its acceptance policy or [#29's SAT direction][sat].
Keep R-ENV reproduction evidence intact. The #33 projection retains
#28's recovery rows. Reconcile the separately approved R-ENV → R-ATP → R0
prerequisite during integration.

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
  Its [registered follow-up][followup] requires compatible exact pins
  and actual executable, runtime and codec readiness for M1c. A schedule
  change needs separate approval.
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
The [#33 amendment][pricing] already allows **3.33 / 8.37 / 25.32**
additional processor hours over #28 for S-FRONT, M-DEF, M-ROOT, M-RAW
and M-PROOF under its stated assumptions. Do not add those hours to
Base or charge the processor contingency automatically. Check local
declaration and witness support against that scope and the existing
M-SEQ and A-BOOL budgets first. Charge only verified gaps after review
with processor and Formal owners. Scope any missing trusted basis
separately. Re-estimate from the first real derivations, rejection
cases and cold, warm and edited consumer costs.

[alignment]: https://github.com/aabaa/mizar-evo-base/pull/2#issuecomment-7651579629
[coordination]: https://github.com/aabaa/mizar-evo/issues/30#issuecomment-7651586563
[followup]: https://github.com/aabaa/mizar-evo-formal/issues/60#issuecomment-7651586042
[approved]: https://github.com/aabaa/mizar-evo/blob/5e1d429ed1ef6654bcad767369b020c870c42dbe/doc/design/spec_32_tg_membership.md
[radix]: https://github.com/aabaa/mizar-evo/blob/5e1d429ed1ef6654bcad767369b020c870c42dbe/doc/spec/en/03.type_system.md#34-built-in-types
[prelude]: https://github.com/aabaa/mizar-evo/blob/5e1d429ed1ef6654bcad767369b020c870c42dbe/doc/spec/en/12.modules_and_namespaces.md#123-import-statements
[authority]: https://github.com/aabaa/mizar-evo/blob/5e1d429ed1ef6654bcad767369b020c870c42dbe/doc/spec/en/23.package_management_and_build_system.md#232-versioning-and-dependency-resolution
[chains]: https://github.com/aabaa/mizar-evo/blob/5e1d429ed1ef6654bcad767369b020c870c42dbe/doc/spec/en/14.formulas.md#1421-predicate-applications
[greatest]: https://github.com/aabaa/mizar-evo/blob/5e1d429ed1ef6654bcad767369b020c870c42dbe/doc/spec/en/19.overload_resolution.md#194-overload-resolution-algorithm
[aliases]: https://github.com/aabaa/mizar-evo/blob/5e1d429ed1ef6654bcad767369b020c870c42dbe/doc/spec/en/11.symbol_management.md#1111-predicate-synonyms-and-antonyms
[refine]: https://github.com/aabaa/mizar-evo/blob/5e1d429ed1ef6654bcad767369b020c870c42dbe/doc/spec/en/09.predicates.md#96-predicate-redefinition
[bound]: https://github.com/aabaa/mizar-evo/blob/5e1d429ed1ef6654bcad767369b020c870c42dbe/doc/spec/en/13.term_expression.md#1342-set-comprehension-fraenkel-operator
[evidence]: https://github.com/aabaa/mizar-evo/blob/5e1d429ed1ef6654bcad767369b020c870c42dbe/doc/spec/en/21.source_code_annotation_and_atp.md#2175-kernel-evidence-format
[first]: https://github.com/aabaa/mizar-evo/blob/5e1d429ed1ef6654bcad767369b020c870c42dbe/doc/design/todo.md#first-source-pairs-to-freeze
[amended]: https://github.com/aabaa/mizar-evo/blob/5e1d429ed1ef6654bcad767369b020c870c42dbe/doc/design/phase4/dag.tsv
[pricing]: https://github.com/aabaa/mizar-evo/blob/5e1d429ed1ef6654bcad767369b020c870c42dbe/doc/design/todo.md#membership-amendment-proposal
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
