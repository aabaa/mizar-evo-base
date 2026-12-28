# From a supplied row bound to a partition

**Comparison.** [CoveredRowPartition](src/covered_row_partition.miz#L88-L121)
passed once in isolation. It constructs Q by Separation inside the supplied
B and proves both row conditions and the entire partition conclusion for
that same Q whenever B contains a row for every point of A.

**Formal acceptance.** Declaration admission and independent certification
remain open. This original Base result changes no pin, qualification or
MML credit.

## What the bound must contain

Keep the four hypotheses of [BoundedRowFamily](src/bounded_row_family.miz#L45-L51).
E is contained in A × A, reflexive on A, symmetric and transitive. Write
Row(x,C) for the equivalence y ∈ C ⇔ (x,y) ∈ E for **every object** y.
Uppercase variables below denote sets and lowercase variables denote objects.

For any B, the [unique cut](src/covered_row_partition.miz#L123-L144) is

    z ∈ Q  ⇔  z ∈ B ∧ ∃ C (z = C ∧ ∃ x ∈ A Row(x,C)).

Hence Q ⊆ B and each member of Q is a represented row. The theorem
proves two implications with this same B and Q.

1. Suppose B is supplied with the membership law
   **z ∈ B ⇔ ∃ C (z = C ∧ C ⊆ A)** for all objects z.
   [Supply](src/covered_row_partition.miz#L174-L212) separates
   Cₓ = {y ∈ A | (x,y) ∈ E} for each x ∈ A. The square bound ensures
   every successor lies in A, so Cₓ passes the full row test. Cₓ itself
   witnesses the subset test at z = Cₓ. This gives a row in B at every x.
2. Suppose just **∀ x ∈ A, ∃ C ∈ B Row(x,C)**. B may omit other subsets
   and contain unrelated objects. [Classes](src/covered_row_partition.miz#L225-L265)
   uses C and x to pass the cut at z = C. The same C witnesses the row
   at x in Q. Together with [Origins](src/covered_row_partition.miz#L214-L223)
   this gives both [row conditions](src/equivalence_partition.miz#L45-L49).
   Every block is a nonempty subset of A, the blocks cover A, and any
   two meeting at a point of A coincide. For arbitrary objects x and y,

       (x,y) ∈ E  ⇔  ∃ C ∈ Q (x ∈ C ∧ y ∈ C).

For A empty the cut is empty. If A is inhabited and B empty the second
hypothesis fails. No existence of B, unrestricted quotient or general
union is inferred. The supplied membership law is local to the first
implication. The [TG reference](interface.json#L16) describes a containing
set in its universe clause and supplies no checked instance here.

## Exact dependencies

The two earlier comparisons identify the mathematical construction and
the conclusion. The only imports in the new comparison were `.relations`
and `.subset`. Neither previous theorem was imported, replayed as an
owner, or assumed. No stored proof trace was used.

- [BoundedRowFamily](bounded_row_family.md) supplies the source pattern.
  [Lines 2–44](src/covered_row_partition.miz#L2-L44) reproduce its imports
  and five private definitions byte for byte. Both cuts use the existing
  [Separation derivation](interface.json#L19). Uniqueness by extensionality
  identifies the result with #34's Q for the same A, E and B. The
  [retention witnesses](src/bounded_row_family.miz#L139-L152) now feed an
  existential conclusion in Q.
- [EquivalencePartition](partition_correspondence.md#correspondence) takes
  a supplied Q. Here [Transfer](src/covered_row_partition.miz#L226-L448)
  specializes its [block and relation arguments](src/equivalence_partition.miz#L105-L280)
  to `selected_rows(A,E,B)`, using the derived representatives and classes.
  The local spelling of `class_row` is `exact_row`, with the same body.
  The forward edge argument unfolds `HasRowDef` to obtain its witness.
  Symmetry and transitivity allow each member to represent its block.
  Extensionality then gives overlap equality. Reflexivity gives coverage
  from the diagonal of the recovered relation.

SHA-256 of the two unchanged reference sources, excluded from the run

```text
2910881f3e39ccbad24936f5db113a1f101cb74c34165a5c0b16b5d267b4d05b  foundation/src/bounded_row_family.miz
39cac662b29215fa90c4a2694378bfc6f342ffa52a8851673693eecf7474be73  foundation/src/equivalence_partition.miz
```

## Isolated comparison record

Base #34 parent `7615742fc8f8470f9cf36c581d4bafb201303a37`, tree
`4553211d49798934576d226282464cda25228de0`. The comparator’s embedded
checkout was clean at `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
ELF build ID `70ab2d00e6d30c48ab3fd6327c20e947309faa63` and SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`
matched the [previous record](bounded_row_family.md#isolated-comparison-record).
The binary and seven input hashes matched before and after the invocation.

One invocation in `/tmp/base34-covered.Bss0qBiF/initial` with one new theorem,
eleven private definitions and six unchanged package and import files.
No correction or combined package run.

```sh
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 taskset -c 6 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

Exit 0. CPU time was 0.47 s user and 0.24 s system, wall time 0.72 s,
peak RSS 37544 KiB. Stderr was empty. Stdout was one line, 93 bytes
including LF.

```json
{"command":"check","error":null,"kind":"command_finished","schema_version":1,"success":true}
```

SHA-256 values including the exact statement from the theorem line
through the LF preceding `proof`

```text
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
4cc0a16309d848c2eb3a967258342aae8afc29c12e40d2900c3e2395db4c7527  foundation/src/covered_row_partition.miz
7d0cccd3eee80cdd9cf81315c118f2422fe1898c9602ca58ea4008a52d2b9b71  statement
984e9c438f3e5eab2b4462a07fc5d996ad982c0dd4b43fe166bdcb61779a8af9  command
9a271f2a916b0b6ee6cecb2426f0b3206ef074578be55d9bc94f6f3fe3ab86aa  exit
73cb901f992f701fa7902d8f23abdf1c870f464b8128c0b2d5e9770f0dabc659  usage
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  stderr
```

Raw inputs, statement, comparator identity, command, exit, streams,
resource log and manifests are preserved in
`/tmp/base34-covered.Bss0qBiF/comparisons.tar.gz`
(SHA-256 `b44e908223ad7c33dfd95cdebeb8d758dbb9402be8ac040ea6ab10e0c5cfd397`).
