# Universal preimages of bounded relations

Two original Base theorems passed isolated comparison. They give four
laws. Declaration admission and independent certification remain open.
No combined package result or formal credit is claimed.

For R ⊆ X × Y and S ⊆ Y, write U_R(S) for the [#605 cut](bounded_universal_preimage.md).
Its test ranges over all objects.

    x ∈ U_R(S)  ⇔  x ∈ X ∧ ∀ y ((x,y) ∈ R ⇒ y ∈ S)

Both modules use the same private definition. As in #605,
[Separation](interface.json#L19) applies to X using the partial identity
on qualifying objects, functional by equality. Extensionality determines
each cut. Neither proof needs a choice of row values.

## Inclusion, intersection and the full target

[BoundedUniversalPreimageAlgebra](src/bounded_universal_preimage_algebra.miz#L19-L31)
constructs the four cuts for S, T, S ∩ T and Y together, for S,T ⊆ Y.
It proves all four source bounds and S ∩ T ⊆ Y using the existing
[intersection definition](src/relations.miz#L1-L6).

* [Monotonicity](src/bounded_universal_preimage_algebra.miz#L68-L105).
  If S ⊆ T then U_R(S) ⊆ U_R(T). Each edge ending in S ends in T.
* [Binary intersection](src/bounded_universal_preimage_algebra.miz#L107-L181).
  U_R(S ∩ T) = U_R(S) ∩ U_R(T). Split each endpoint test into two tests.
  Conversely, apply both row conditions to the same arbitrary edge.
* [Full target](src/bounded_universal_preimage_algebra.miz#L183-L211).
  U_R(Y) = X. The product bound puts every second coordinate in Y.

An empty row in X passes even for S = ∅. An object outside X fails the
source guard even though its row is empty. A row with two values, one
in each of two disjoint targets, passes neither individual universal
test, even though both existential tests succeed.

## Composition with a supplied graph

[UniversalCompositePreimage](src/universal_composite_preimage.miz#L33-L47)
takes F ⊆ A × B, G ⊆ B × C and an independently supplied H with the
exact [CompositePreimage premise](src/composite_preimage.miz#L48-L50)
for every object p, excluding nonpair entries.

    p ∈ H  ⇔  ∃ x,c ((∃ b ((x,b) ∈ F ∧ (b,c) ∈ G)) ∧ p = (x,c))

The bounds put the endpoints of every path in A and C. For T ⊆ C the
theorem constructs Q = U_G(T) ⊆ B, P = U_F(Q) ⊆ A and R = U_H(T) ⊆ A
with all three guarded tests and proves **R = P**.

[Pair injectivity](src/universal_composite_preimage.miz#L72-L81) converts
the supplied law to an edge test. [Forward](src/universal_composite_preimage.miz#L87-L137),
every F-successor b belongs to B. Each G-edge from b completes a path
whose endpoint must lie in T. If b has no G-edge, b still belongs to Q.
[Conversely](src/universal_composite_preimage.miz#L139-L197), each H-edge
supplies a middle witness. Every object belongs to its own singleton, so
the singleton guard in the witness step excludes none. The outer test
puts that witness in Q, and the inner test puts the endpoint in T.
The common source guard gives equality also outside A.

## Prior statements and mathematical overlap

The pre-draft screen used the saved Base header indexes
`/tmp/base36-unit.4qdwfon0/headers.txt` and `/tmp/base-eu.qOtrbh9J/headers`,
the two ES statements and the comparison reports. The archive records
their input digests in `prior.sha256` and the screen in `screen.md`.

* #605 determines one cut and [#609](bounded_preimage_duality.md) relates
  it to an existential preimage of a relative complement. Neither states
  these operations. Under #609 and the corresponding complement laws,
  the first three follow by duality from [existential inclusion, union
  and emptiness](bounded_preimage_operations.md). Inclusion also follows
  from meet preservation by taking S ∩ T = S. The grouped theorem proves
  the universal statements directly, with no claim of logical independence.
* [PreimageIntersection](src/preimage_intersection.miz#L24-L40) uses
  existential hits for a total single-valued surjection. The split row
  above disproves existential meet preservation for arbitrary relations.
  The earlier surjection order tests also compare hits.
* [CompositePreimage](bounded_preimage.md#preimage-along-a-supplied-composite)
  uses existential hits and two total single-valued maps. The tests agree
  on such maps, but diverge on empty and mixed rows. The new equality
  compares universal cuts for arbitrary bounded relations. It neither
  constructs H nor requires an edge to exist. The [path comparisons and
  stops](composite_paths.md#comparison-boundaries) concern path counts,
  construction of a total map, injectivity and surjectivity. The stopped
  two-edge, unit, associativity and reversal statements compare graph
  entries or whole graphs. Here there is one fixed factorization and
  the varying input is a target subset.
* No coordinate cut on a family of environments, least reflexive
  extension or intersection of a family of equivalence relations enters
  either statement. Those stops stand.

## Isolated comparisons

Base parent `08f09338944b1d84b575b6f9c64fc9afb58349aa`. The comparator
checkout was clean at `b909a5faba5cb31877c17e0d6f6359db3972eb55`
before and after every call. ELF build ID
`70ab2d00e6d30c48ab3fd6327c20e947309faa63` and executable SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`
matched [#609](bounded_preimage_duality.md#isolated-comparison).
Each fresh package had the six unchanged shared inputs and one candidate.
No prior proof or trace was run.

| Directory | Exit | Stdout bytes | User + system s | Wall s | Peak RSS KiB |
| --- | ---: | ---: | ---: | ---: | ---: |
| algebra | 1 | 157 | 0.22 + 0.18 | 0.41 | 35460 |
| algebra-correction1 | 0 | 93 | 0.30 + 0.23 | 0.54 | 35456 |
| composition | 0 | 93 | 0.28 + 0.22 | 0.51 | 35460 |

All stderr streams were empty. The initial algebra run reported
`kernel.theorem.unproved` without identifying a step. The correction
kept the public statement byte-identical, separated the row predicate
from the final unfolding and expanded the bound and both directions of
the intersection argument pointwise. Composition passed on its first run.

In each run directory under `/tmp/base-es-algebra.s3OBkTUd` the command
used the absolute working directory for the fresh target.

```sh
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 CARGO_PROFILE_DEV_DEBUG=0 CARGO_INCREMENTAL=0 CARGO_TARGET_DIR="$PWD/target" RAYON_NUM_THREADS=1 OMP_NUM_THREADS=1 taskset -c 4 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

The local archive `/tmp/base-es-algebra.s3OBkTUd/comparisons.tar.gz`
preserves the inputs, statements through their final LF, literal commands,
raw outputs, exits, resource logs, identity checks and manifests.
After pinning both sources, a grouped local check matched the successful
inputs, statements and supplied H premise. A separate finite model over
carriers of size zero through two passed 476 algebra and 2,511 composition
cases. These checks supplement the comparisons. Independent review is pending.

### SHA-256

```text
ad0ad936a04ee0d07cfa5288e0777c79caa31e88eb9f89706454f23493f9d8a2  algebra initial source
70f2495b706a17957e7eb3765394773c648dfdb320ccd9576830903958b3a74b  bounded_universal_preimage_algebra.miz
bac9f9cfd011c592d16017ada6b46670f27f7ac01573bdbabc5f42cccb643e6e  algebra statement, both runs
b2f6deead09010ff1eb1075ca03ab3c24223b290894ea67920fc8bea7d01eacf  universal_composite_preimage.miz
d293cd8372d51941a0eab44c4d28c06f9e5891726e3ba06db49cfbd6b34947f7  composition statement
bed3591d4d82a8031c883cfdd938cb38497b4dc71537292f25f314626018de1a  manifest.sha256
2304908910d669119312f0abf49e6c2405ac2759af676a0f975192de749abc07  comparisons.tar.gz
```
