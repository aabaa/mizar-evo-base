# B19 · A section of the second pullback projection

**Local Draft comparison.** [PullbackSection](src/pullback_section.miz#L141-L183)
passed on the first complete run. The theorem has two conclusions
with independent hypotheses.

| Additional hypothesis | Conclusion |
| --- | --- |
| A supplied S from C to A with F ∘ S = id C | R has the section J(b) = (S(G(b)), b). The endomap E = J ∘ R satisfies E ∘ E = E and Fix(E) = ran(J) = ran(E). |
| G injective | L is injective. |

## Supplied data

F from A to C and G from B to C are total graphs. P is a subset of
A × B containing exactly the pairs (a,b) with F(a) = G(b). The total
graphs L from P to A and R from P to B read the first and second
coordinates. Every graph type includes the full rectangle bound, an
output at every source element and single-valuedness. The bound excludes
nonpair members that a test on pairs alone would miss.

The [carrier and coordinate specification](src/pullback_section.miz#L63-L84)
matches [#108 lines 47–68](https://github.com/aabaa/mizar-evo-base/blob/5cea760739d13e7f0a599cde817012c3f916dc21/foundation/src/bounded_pullback.miz#L47-L68).
Equality of output rows is equality of values on A and B since the
rows are singletons. This draft takes only that specification and the
map types. It needs no B18 adoption, construction, universal property
or extra commutation hypothesis.

## Construction from S

1. Separate U = S ∘ G inside B × A. For an edge (b,a) of U take
   its intermediate c = G(b). Since S(c) = a and F ∘ S = id C,
   [F(a) = c](src/pullback_section.miz#L918-L1018), so (a,b) belongs to P.
2. Separate J inside B × P, retaining precisely the codes
   (b,(a,b)) with (b,a) in U. The [exact row test](src/pullback_section.miz#L1024-L1092)
   gives J(b) = (S(G(b)),b). Totality follows from U and the preceding
   membership argument. Any two outputs decode in A × B and agree in
   both coordinates by functionality of U and the repeated key b.
   [R returns b](src/pullback_section.miz#L1237-L1285), hence R ∘ J = id B.
3. Separate [E = J ∘ R](src/pullback_section.miz#L1286-L1310) inside P × P.
   Explicitly E(a,b) = (S(G(b)),b). Every J output p has an E loop
   by the return edge. Every E output comes from J. Thus the three
   [membership tests](src/pullback_section.miz#L624-L740) for a loop,
   an output of J and an output of E agree on all objects. Following an
   E edge by its target loop gives a two-step path. Functionality forces
   any second step there to be that loop, proving [idempotence](src/pullback_section.miz#L756-L807).

The source writes `composes(F,G,H)` for H = G ∘ F. All composite
equations test both directions on arbitrary endpoints. For B empty,
P, J and E are empty. No representative selection, choice principle
or set of all maps is used.

## Injectivity of L

[The second implication](src/pullback_section.miz#L1330-L1519) lies
outside the quantifier over S. If two members of P have first
coordinate a, write them as (a,b) and (a,d). Totality gives F(a),
which equals both G(b) and G(d). Injectivity of G forces b = d.

For example, take A and C singleton and B of size two. The unique
F has a section and L is constant on two points. Conversely take
A = B = {0}, C = {0,1} and both maps inclusions. G is injective
and L is injective although F has no right inverse.

## Comparison and prior work

This original Base comparison imports only relations and subset on
`966bd357269e7e20ad62211fa444f634ef034749`. The saved screen covered
263 attempts in 20 series and earlier STOP notices. No equivalent
target was found. #92 compares supplied splittings. Here the right
inverse of R is constructed. The local proof reuses
[ReturnLaw from #92](https://github.com/aabaa/mizar-evo-base/blob/291f3ebd8897f21d8a54fe54c6971791cebd4dd4/foundation/src/idempotent_self_map_splitting.miz#L1159-L1256)
and [Ends through Compose from B14](https://github.com/aabaa/mizar-evo-base/blob/e3ccee13828d4bab7b6d45ba48a47262362ff955/foundation/src/splitting_factorization.miz#L189-L489).
B22's unlocalized `kernel.theorem.unproved` and earlier STOPs remain
closed. Only the new theorem was submitted.

| Frozen item | SHA-256 |
| --- | --- |
| Public statement | `23718dfc8877f82a33b60b06d59ecf50fa4b568d771de5cf0d54d0e24a57a9bc` |
| Plan | `be77a148ceef20f9ef919a7ec82c7155418f79b75cca89f63b8fde6654b03a71` |
| Complete module | `d433a1457ca2acd95181fad70e1a7bf707e993294d3a63596fd6cb24d54cda23` |
| Existing comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

The saved processor record identifies
`b909a5faba5cb31877c17e0d6f6359db3972eb55`. Both manifests, Cargo.lock,
Foundation lib.rs and the two imported sources matched the B18 and
B22 input hashes. Run 001 used these six files and the complete new
module in an isolated workspace on CPU 5 with a 55 CPU second limit,
59 wall seconds and 2 GiB of address space.

```sh
cargo metadata --locked --offline --format-version 1
cargo-mizar-fixed mizar verify --locked --offline --message-format json
```

Both commands exited 0 with empty stderr. Metadata contained only
local Base 0.1.0 with no dependencies. Verification reported success
without diagnostics. The six-atom limit was unchanged. No build, Formal
metadata workaround, correction, slice or replay.

A separate read-only audit checked the saved contract, inputs, witness
terms, commands and results. Finite controls for carrier sizes 0–3
checked 1,842 pairs of maps, including 724 with G injective, and 475
triples with a supplied section. Among the triples, 147 gave a
nonidentity E and 296 had L noninjective. Independent counts by fiber
size agreed. These tests carry no proof credit.

Local comparison only. No admission, coverage, pin or Kernel change.
