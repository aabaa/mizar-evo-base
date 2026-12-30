# B38 · Testing image and preimage recovery on singletons

[ImagePreimageSingletons](src/image_preimage_singletons.miz#L92-L121)
passed its first and only isolated comparison. This is an original
[Base draft for B38](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8221760225).
The supplied graph F lies in A × B, has an output in B at each point
of A and is single-valued. Write f for this map.

Each row gives three equivalent conditions.

| All subsets | Singleton test | Map property |
| --- | --- | --- |
| f⁻¹[f[S]] = S for every S ⊆ A | f⁻¹[f[{a}]] = {a} for every a ∈ A | f is injective |
| f[f⁻¹[T]] = T for every T ⊆ B | f[f⁻¹[{b}]] = {b} for every b ∈ B | f is surjective onto B |

Equality is stated by membership on **all objects**. The
[tests](src/image_preimage_singletons.miz#L22-L58) substitute the
membership laws of [RestrictionImage](https://github.com/aabaa/mizar-evo-base/blob/e419910f8a58f92c0c7420d4f590928d734a0b76/foundation/src/relation_restriction.miz#L41-L46)
and [BoundedRelationPreimage](https://github.com/aabaa/mizar-evo-base/blob/0d82903a376c94240a7d4e94b98809c341434107/foundation/src/bounded_relation_preimage.miz#L24-L32)
into each other. The rectangle bounds the intermediate witness by B
or A respectively. Only `.relations` and `.subset` are imported.
The [singleton](src/image_preimage_singletons.miz#L140-L152) is
`unordered_pair(a,a)`. No set of subsets or choice of representatives
is required.

## Why one point suffices

The [source](src/image_preimage_singletons.miz#L220-L374) and
[target](src/image_preimage_singletons.miz#L442-L596) arguments lift
singleton recovery without using any map laws. For a member of the
supplied subset, recovery of its singleton supplies an incident edge.
The same edge witnesses its return from the larger subset. Conversely,
each returned point used one member of that subset. Keeping just that
member preserves the witness. The singleton test identifies the returned
point with the member. The converse from all subsets follows by testing
each bounded singleton.

* [Source test](src/image_preimage_singletons.miz#L598-L684).
  Totality returns a from {a}. Injectivity excludes any other input.
  Conversely, if x and u share a value, [x returns from {u}](src/image_preimage_singletons.miz#L773-L829),
  so x = u.
* [Target test](src/image_preimage_singletons.miz#L685-L770).
  Surjectivity returns b from {b}. Single-valuedness excludes any
  other output. Conversely, [return of b](src/image_preimage_singletons.miz#L832-L863)
  supplies an input over b. In particular an unused b witnesses failure
  even when every subset of the actual range is recovered.

For example, let f(0) = f(1) = p with target {p,q}. The source singleton
{0} returns {0,1}, and the target singleton {q} returns the empty set.
If A is empty the source test is vacuous and the target test holds
exactly when B is empty.

## Prior work and comparison

The screen covered 280 saved attempts in 37 series and 297 reachable
Foundation source and note revisions. The saturation comparison treats
least saturated supersets and labels on the actual range. The adjunction
and closure results use supplied universal preimages. The stopped
surjection goal at `7856854` also sought an intersection law. B27's
stopped converse composites would encode the singleton tests by
diagonal equalities. This proof uses the individual membership witnesses
directly and lifts singleton recovery independently of both map properties.
It uses no saturation, adjunction, diagonal construction or stopped lemma.

| Frozen item | Identity |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Public statement SHA-256 | `405a00b114c3bfb6f90cf00c81c3a9c5dfa5f7362962fa1afd034510f06fd7fa` |
| Module SHA-256 | `ef84af77524efbf103855edb39ef282a84daaa4ae4293c726f98fb7860abdda4` |

Run 001 used the six unchanged shared files and this module. Metadata
and verification ran locked and offline with the six-atom limit unchanged.
Both exited 0 with empty stderr. A read-only check reconstructed the
four equivalences and matched the saved commands, seven input hashes
and success record. Separate finite checks covered 5,705 maps on carriers
of sizes 0 through 5 and all four combinations of the two properties.

Comparison only. No replay, admission, certification, coverage credit,
pin change, Kernel/TCB change or merge. Prior STOP decisions stand.
