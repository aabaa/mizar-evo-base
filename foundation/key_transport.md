# Staged transport of position tables along injections

**STOP after one correction.** Neither complete input passed the fixed
comparator. The [second input](comparison/key_transport.miz.stopped)
is preserved outside loadable sources. The arguments below are mathematical
arguments only. Both attempts count against this branch. Do not retry,
slice or rename the stopped comparison.

## Scope and prior results

This is [M1](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8212360607)
on [Base #94](https://github.com/aabaa/mizar-evo-base/pull/94#issuecomment-8210537482)
at `3ce8ee79336ebb41b0b6849efbf32d0f6ded2bf6`. Its
[one-step theorem](src/idempotent_self_map_splitting.miz#L802)
gives the bounded image, lookup at each key, support, equivalence of
single-valuedness and recovery. [Base #98](https://github.com/aabaa/mizar-evo-base/pull/98)
concerns updates. Here the image test is taken directly from #94.
The [noninjective and closure](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8212184581)
and [saturation](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8212455143)
STOPs remain closed. There is no dependency on those branches or on a
general graph unit, associativity or injectivity comparison.

## Mathematical argument

Let F ⊆ A × B and G ⊆ B × C be total, single-valued and injective.
For R ⊆ A × I, write F[R] for the position table whose row (b,i)
has an origin (a,i) ∈ R with (a,b) ∈ F. Write F*V for the pullback
of a table V ⊆ B × I, cut inside A × I by the test that some b
satisfies (a,b) ∈ F and (b,i) ∈ V. All coordinates range over objects.

**Construction.** Apply [BoundedComposition](https://github.com/aabaa/mizar-evo-base/blob/2b39c6a04ee95147f428658f637aad7dbd0ebdf4/foundation/src/bounded_composition.miz#L34)
to A, B, F, G. Its unique H consists exactly of pairs (a,c) with
a path (a,b) ∈ F, (b,c) ∈ G. It lies in A × graph_range(G), and
each member of graph_range(G) lies in C by the bound on G. Each
a ∈ A has a path by totality. Its endpoint is unique by single-valuedness
first of F and then of G. Equal endpoints force equal middle keys by
injectivity of G, then equal starts by injectivity of F.

**Forward transport.** Apply #94 to obtain S = F[R] and again to obtain
T = G[S]. For every c and i,

    (c,i) ∈ T  ⇔  ∃ b,a  G(b,c) ∧ F(a,b) ∧ R(a,i)
               ⇔  ∃ a    H(a,c) ∧ R(a,i).

Here G(b,c) abbreviates (b,c) ∈ G, and similarly for the other graphs.
In one direction join the two edges through b. In the other, open the
path in H and use the same a to witness (b,i) ∈ S. Thus T itself
witnesses H[R]. Every competing direct image D lies in C × I, as does T.
Each member of either is a pair, so the pair test gives T = D on all
objects. A stray nonpair would invalidate this inference without the bounds.

**Reverse order and identity.** For any V ⊆ C × I, including tables
with rows outside the composite image, (a,i) ∈ F*(G*V) iff there
are b,c with F(a,b), G(b,c) and V(c,i). The F edge guarantees b ∈ B,
so the intermediate cut loses no witness. Joining or opening the path
gives H*V. Both cuts lie in A × I, hence F*(G*V) = H*V.
For the supplied diagonal injection J on A, the loop at a witnesses
both tests on every row of R. Any witness in either direction must
equal a. Thus J[R] = R = J*R, including for empty R.

**Two tables.** Take P ⊆ A × I and use the same F for S = F[R]
and T = F[P]. If R ⊆ P, every row of S has an origin in R and hence
in P. Conversely, for each (a,i) ∈ R choose its total F edge to b.
If S ⊆ T then (b,i) ∈ T, and the lookup equivalence gives (a,i) ∈ P.
Applying inclusion both ways gives R = P iff S = T.

For every F edge (a,b) the two lookup equivalences preserve and
reflect disagreement at i, including absence on either side. Totality
carries each source disagreement forward. A target disagreement supplies
an edge back because at least one table contains the row. For i ≠ j,
R(a,i) and P(a,j) hold together iff S(b,i) and T(b,j) do. Apply
these statements successively along F and G to obtain them for the
direct image as well. No table needs to be total or single-valued.
Using different injections could hide a difference, for example when
the sole occupied keys of two distinct tables map to the same key.

## Saved review

The public statements, definitions and proof plan were recorded before
run 001. The complete inputs used the same 11 files, with only the new
consumer changing. The original #94 module and #21 construction were
included solely as dependencies. The processor revision from the saved
record was `b909a5faba5cb31877c17e0d6f6359db3972eb55`. The executable
matched SHA-256 `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`.

| Run | Consumer SHA-256 | Metadata | Verify |
| --- | --- | --- | --- |
| 001 | `d953a781d58450e633f7da63b7b7c62d75db00c00a670cedea7f4b5761f46ca6` | 0 | 1 |
| 002 | `024d11afc4b6e6c01d2b7c5a788c9fcd01cf97a49ec2a916b77e285f1517611f` | 0 | 1 |

Both isolated workspaces used locked offline metadata and verification
with the unchanged six-atom limit. Metadata listed local base 0.1.0
with no dependencies. Both verification stderr streams were empty.
Both stdout streams contained the same complete diagnostic.

```json
{"command":"verify","error":"base: key_transport: subset.source.unsupported_or_inconsistent","kind":"command_finished","schema_version":1,"success":false}
```

The one correction used a private abbreviation for the quantified
diagonal test inside the identity argument. The diagnostic identifies
no failing line or premise. Its recurrence ended verification immediately.

A separate read-only script checked the saved commands, package bytes,
public statements and raw results. Independent finite enumeration covered
all injections on initial segments with |A| ≤ 2, |B| ≤ 3, |C| ≤ 4 and
|I| ≤ 2. It checked 425 chains, 5,795 source cases, 63,195 ordered
table pairs and 91,777 target cases, including 85,982 with a row outside
the composite image. These checks give no formal verification credit.
No new axioms, ordinary acceptance, Formal pin, signatures, Kernel,
TCB or HOLD changes.
