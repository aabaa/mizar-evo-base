# B18 · A bounded pullback of two supplied maps

**Local Draft comparison.** [BoundedPullback](src/bounded_pullback.miz#L133-L179)
passed on its first complete run. This is an original Base theorem on
`966bd357269e7e20ad62211fa444f634ef034749`. The only imports are
[relations](src/relations.miz) and [subset](src/subset.miz).

## Statement

Let F be a total map from A to C and G a total map from B to C.
There exist a set P and total maps L from P to A and R from P to B
such that

* P = { (a,b) ∈ A × B | F(a) = G(b) }.
* L(a,b) = a and R(a,b) = b on P, and F ∘ L = G ∘ R.
* For every set X and total maps U from X to A and V from X to B with
  F ∘ U = G ∘ V, there is exactly one total H from X to P satisfying
  L ∘ H = U and R ∘ H = V.

Each graph lies in its endpoint rectangle, has an output at every
source element and is single-valued. Composite equations compare paths
at all pairs of objects. In the source, `composes(H,L,U)` means L ∘ H = U.
The agreement test compares entire output rows. For a ∈ A and b ∈ B
these rows are singletons by the supplied map hypotheses.

## Construction

| Witness | Separation bound | Retained entries |
| --- | --- | --- |
| P | A × B | Pairs with equal output rows |
| L | P × A | ((a,b),a) |
| R | P × B | ((a,b),b) |
| H | X × P | (x,(a,b)) with (x,a) ∈ U and (x,b) ∈ V |

[The four cuts](src/bounded_pullback.miz#L80-L110) use only existing
rectangles. [Separate](src/bounded_pullback.miz#L312) decodes the first
cut. [Project](src/bounded_pullback.miz#L339) decomposes each element of
P and uses ordered pair injectivity for uniqueness of each coordinate.
[Square](src/bounded_pullback.miz#L599) reads both paths at these
coordinates. Either path forces its source into P.

For arbitrary compatible U and V, [Land](src/bounded_pullback.miz#L897)
uses single-valuedness to read both paths from x at the specified outputs
a and b. Their agreement places (a,b) in P. [Cells](src/bounded_pullback.miz#L1003)
therefore gives an exact test for H. Totality follows by pairing the
two outputs at x, and functionality follows coordinatewise. Reading
both projections at this common output gives the
[two triangles](src/bounded_pullback.miz#L1222-L1403), including at endpoints
outside X.

For a [competing T](src/bounded_pullback.miz#L1407) the only hypotheses
are its type and the two triangles. Every member of T decodes to a row
(x,(a,b)). Its coordinates give U and V edges, so T ⊆ H. Since T is total
on X and H is single-valued, [Maximal](src/bounded_pullback.miz#L722)
gives the reverse inclusion and equality as sets. The bounds exclude
extra nonpairs that would escape tests on ordered pairs.

If A or B is empty, or the images are disjoint, P is empty. A compatible
cone then forces X empty and the sole mediator is empty. With C empty
both input domains must be empty. Surjectivity is unnecessary even for
the projections. For example, images {0,1} and {1,2} in {0,1,2} give
pairs only over 1, so each projection misses some points.

## Scope and evidence

The graph vocabulary and [local proofs Ends through Follow](src/bounded_pullback.miz#L181-L265)
reuse [B14 lines 189–273](https://github.com/aabaa/mizar-evo-base/blob/e3ccee13828d4bab7b6d45ba48a47262362ff955/foundation/src/splitting_factorization.miz#L189-L273)
within this proof. The comparison needs no earlier theorem module,
#106, choice principle, set of all maps or new axiom.

The preflight screened local STOP notices and 261 saved records across
18 Base series. It checked the explicit proof profile, including the
missing `take` cases in #100 and #102. The single theorem contains six
witness statements. The propositional limit remained six atoms.

| Frozen item | SHA-256 |
| --- | --- |
| Public statement | `868241f932ffe5151e419173f3574675878dfbd618ab56c27f98ddbc60e351f0` |
| Plan | `2825f529c74ff8ad48106da98f568d095f1d9f5460a07bfc6335e4acc09ba08a` |
| Complete module | `91333d8a5a56013cb593ec9d97732235d306ae32591a3a578001f29433d7c872` |
| Saved comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

Saved processor provenance identifies `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
Run 001 used both manifests, Cargo.lock, Foundation lib.rs, the two
imports and this entire module. The six common inputs matched B17
byte for byte. The run used fresh directories, CPU 5, 55 CPU seconds,
59 wall seconds and a 2 GiB address limit.

```sh
cargo metadata --locked --offline --format-version 1
cargo-mizar-fixed mizar verify --locked --offline --message-format json
```

Both commands exited 0 with empty stderr. Cargo reported only local
Base 0.1.0 with no dependencies. Verification returned a single success
record with no diagnostics. No Formal metadata workaround, build,
correction, diagnostic slice or replay.

A separate script checked the saved formula, witnesses, input hashes,
commands and results. Finite controls for sizes 0–3 checked 1,842 pairs
of input maps and 811,470 incoming pairs. Exactly 74,112 were compatible,
each with one mediator. Independent counts by fiber size agreed. These
checks add no proof credit.

Comparison only. No admission, coverage, pin, signature, Kernel, TCB
or HOLD change.
