# B34 · Rectangle restriction and relation composition

[RectangleComposition](src/rectangle_composition.miz#L49-L68) passed
its first and only isolated comparison. This original Base draft for
[Formal #39, B34](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8219723918)
has no ordinary admission or coverage credit.

## Statement

Let R ⊆ A × B and S ⊆ B × C. Follow R first and S second, writing
H = S ∘ R. For U ⊆ A and V ⊆ C, form T = H ∩ (U × V). Then

    T = (S ∩ (B × V)) ∘ (R ∩ (U × B)).

For each W ⊆ B, form

    D = (S ∩ (W × V)) ∘ (R ∩ (U × W)).

Then D ⊆ T. **Equality holds exactly when every (x,z) in T has some
y in W with (x,y) in R and (y,z) in S.** The choice of y may depend on
both endpoints. Empty carriers, missing rows and multiple outputs are
allowed. No composite is supplied as a hypothesis.

## Argument

1. [Separate H inside A × C](src/rectangle_composition.miz#L112-L181)
   by the two-edge path test. The two graph bounds place every path
   endpoint in this product. Consequently the test works for all
   objects x and z. Each member of H is a pair.
2. [Read both restricted edges](src/rectangle_composition.miz#L248-L362)
   at the same middle point y. A path through the cuts exists exactly
   when x belongs to U, z belongs to V and some middle point belongs
   to W and joins the two edges. Conversely these facts put the very
   same edges in the two cuts. [Take W = B](src/rectangle_composition.miz#L365-L409).
   The first rectangle already places every middle point in B. Thus
   T itself realizes the composite on the right of the first equality.
3. [Filter T](src/rectangle_composition.miz#L412-L471) by existence of
   a middle point in W. Forgetting membership in W gives an original
   path, so this filter has exactly the second composite's edges.
   The construction gives D ⊆ T even on arbitrary objects.
4. [If D = T](src/rectangle_composition.miz#L475-L582), the filter
   supplies a witness for every pair in T. Conversely every member of
   T decomposes into a pair in U × V. A witness for that pair puts it
   in D. Extensionality gives equality. The [three constructions](src/rectangle_composition.miz#L584-L676)
   choose H before U,V and T before W.

For example, let U = A = {a}, V = C = {c}, B = {0,1}, R = A × B
and S = B × C. Taking W = {0} loses the route through 1 and retains
the only pair (a,c). Taking W empty loses the pair too. In general,
an empty W gives equality exactly when T is empty.

Even preserving both projections can lose pairs. Take A = C = {0,1},
B = {0,1,2}, U = A and V = C. Put R = {(0,0),(1,1),(0,2)} and
S = {(0,0),(1,1),(2,1)}. With W = {0,1} the pair (0,1) disappears
while both diagonal pairs survive.

## Prior work and dependencies

The screen covered 275 saved Base attempts across 32 series and 291
reachable Foundation source and note revisions. No equivalent target
or identified common failing step was found. B27 compares converse
composites with diagonals. B32 transports equalizers of parallel total
maps. Both stopped with an unlocalized unproved theorem and remain
closed. B21 (#110) uses partial identities on one relation. Range
matching and range envelopes track a projected value. B34 keeps both
endpoints fixed across two arbitrary relations.

Only the parent modules `.relations` and `.subset` are imported. Local
proofs use the bounded part of B14's path construction (`e3ccee1`),
B21's pair tests (`6875233`), B29's product decomposition (`3b4ebc4`)
and the extensionality argument used in B33. The six shared files
matched the successful individual inputs. No prior theorem, combined
package result or stopped comparison is assumed.

## Comparison record

| Item | Identity |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement SHA-256 | `7f09545ec5af68e5c469601df824cc91983614d93e43178f9815302cda577793` |
| Module SHA-256 | `7f17b246da657a02636e5850388e3e20d134388917f3c49f8efba4a2ef47dba7` |

Before reservation, a local hash check needed a Path object in place
of a filename string. Both preflight manifests bind the same module.
Run 001 used assigned CPU 6 and the fixed six-atom limit. Cargo metadata
and verification both ran locked and offline, exited 0 and wrote no
stderr. Metadata listed only dependency-free Base 0.1.0. A separate
read-only audit reconstructed the statement and checked the commands,
single success record, seven file hashes before and after, and all
prior records. No old test, retry, pin, Kernel/TCB or HOLD change, or merge.

Separate finite checks covered 11,656 relation pairs and 1,236,958
choices of cuts on disjoint and overlapping carriers of sizes up to
2, 3 and 2. Inclusion was strict in 214,944 cases. In 59,752 cases
equality held despite losing a witness. These checks confer no proof credit.
