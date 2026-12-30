# Commuting idempotent self-maps

[CommutingIdempotentSelfMaps](src/idempotent_self_map_splitting.miz#L807)
is an original Base comparison on Draft #90 at
`57450459fc8ba44c3e7c044b5e119d836e2c13de`. The first 747 lines are
unchanged. Appending the result in that module shares the private map,
path, square and fixed-set definitions. The public statement spells out
the graph conditions.

## What the proof constructs

Only the set D and the two total single-valued graphs P and Q on D are
inputs. Read Q first, then P. The proof separates C from D × D by the
existence of a Q-edge followed by a P-edge. The row conditions put both
endpoints in D, so this cut loses no path and contains no nonpairs.
Totality supplies the two successive edges. Functionality first identifies
the middle point and then the endpoint. The local claim `Laws` analyzes
any graph satisfying this description. The final `take composite_on(D,Q,P)`
supplies the graph itself, including for empty D.

| Hypotheses beyond the two maps | Conclusion |
| --- | --- |
| C = Q | im Q ⊆ im P |
| P² = P | im Q ⊆ im P iff C = Q |
| P² = P, Q² = Q and P ∘ Q = Q ∘ P | C² = C, im C = Fix(P) ∩ Fix(Q), and C restricts to the identity there |

For absorption, each output of P has a loop by its square law and
functionality. If Q lands in that image, appending or removing the loop
gives agreement on ordered pairs. The row conditions extend agreement to
every object, proving set equality. This argument uses no square law for Q.

For the last row, commutation lets either map be read last. Thus every
output belongs to both images and is fixed by both maps. Conversely, two
loops at a common fixed point compose to a loop there. Uniqueness forces
any second step from an output to follow its loop. The proof constructs
F and G by the existing fixed cuts in D. For I = F ∩ G it tests the
actual restriction C ∩ (I × D) on all pairs, obtaining exactly x ∈ I and
x = z for the pair (x,z).

## Boundary checks

Tuples list values starting at input 0. These examples check the scope of
the implications independently of the proof.

* P = (1,0) and Q = (0,1) have equal images, but P ∘ Q differs from Q.
  Here P is not idempotent.
* P = (0,1,0) and Q = (0,1,1) are idempotent with equal images.
  P ∘ Q = Q and Q ∘ P = P, so absorption does not force commutation.
* The two constants P = (0,0) and Q = (1,1) have an idempotent composite
  and disjoint fixed sets. They do not commute.

## Comparison record

This record applies only to [#91](https://github.com/aabaa/mizar-evo-base/commit/bf760cf9105e43f5f73b35a8a9b110302482474e).
The source links above point to the joined draft, which has had static review only.

The copied dev3 comparator for
`b909a5faba5cb31877c17e0d6f6359db3972eb55` matched the supplied SHA-256.
The x86-64 ELF loader, libc and libgcc_s resolved. The supported
`mizar --help` output matched the supplied reference. The driver manifest
records 0.1.0. The CLI does not report a revision via `--version`.

| Input | SHA-256 |
| --- | --- |
| Comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Parent module | `d653198c2e3de4eb1b7769adc2f896032b117b06bb514d559e3f8dbbcd28ab48` |
| Verified module (#91 only) | `cfde4509c9197d6d203acfc36e7e78eab1fc9071756adaefb2768d8a5ff5f22c` |

The isolated input contained the unchanged workspace manifest and lock,
Foundation manifest and lib.rs, the two imports relations.miz and
subset.miz, and the extended module. Cargo home, home, temporary and
target directories were fresh. Both commands exited 0.

```sh
cargo metadata --locked --offline --format-version 1
cargo-mizar-fixed mizar verify --locked --offline --message-format json
```

Metadata reported only local base 0.1.0 with no package dependencies.
Verification returned `success: true` with no diagnostics. Only the full
extended module counts as evidence. Development checks of partial claims
were excluded. No separate #90 run, build, external solver, rule change,
choice principle or axiom was used. The existing six-atom limit stayed
in force. This comparison makes no downstream coverage, admission, pin,
Kernel or TCB change.
