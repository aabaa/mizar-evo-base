# Total function graphs in a supplied set

**Comparison.** [BoundedFunctionFamily](src/bounded_function_family.miz#L34-L51)
passed in isolation after one proof correction with the original statement.

**Formal acceptance.** Declaration admission and independent certification
remain open. This original Base result changes no pin or dependency and
claims no qualification or MML credit.

## Which graphs survive

For arbitrary sets X, Y and B, write F(x,y) for membership of the
[ordered pair](src/relations.miz#L14-L18) in F. The [graph test](src/bounded_function_family.miz#L5-L11)
requires all three conditions below. The variables x, y and v range over
objects.

1. F ⊆ X × Y. This excludes nonpairs and edges with either endpoint outside
   its carrier.
2. For every x ∈ X there is a y ∈ Y with F(x,y).
3. Whenever F(x,y) and F(x,v), y = v.

The [cut](src/bounded_function_family.miz#L13-L25) uses the existing
[Separation derivation](interface.json#L19) on B. With X and Y fixed,
the partial identity on qualifying objects is functional by equality.
For every object z the resulting set Q satisfies

    z ∈ Q  ⇔  z ∈ B ∧ ∃ F set (z = F ∧ F passes the graph test).

The set witness types the graph operations even when z is an object
variable. The law gives Q ⊆ B. Any set U satisfying it agrees with Q
at every object, so extensionality gives U = Q without a bound on U.
For each qualifying F, [use F itself as the witness](src/bounded_function_family.miz#L74-L85)
to obtain F ∈ Q iff F ∈ B. No condition is imposed on other members of B.

| Carriers | Result |
| --- | --- |
| X empty, any Y (including empty) | Q = {∅} if ∅ ∈ B, and Q = ∅ otherwise. |
| X nonempty, Y empty | Q = ∅ for every B. |

In the [first case](src/bounded_function_family.miz#L87-L113) the product
is empty and its only subgraph passes both remaining tests vacuously.
In the [second](src/bounded_function_family.miz#L115-L134), totality of
any retained graph would force X to be empty. Empty B always gives empty Q.

## Relation to previous goals

The local Base and Formal statement and failure records showed no
equivalent construction. [BoundedRowFamily](bounded_row_family.md) and
its coverage and least-bound results select classes of one fixed
equivalence relation. Here each candidate is itself a graph. Two retained
graphs can even agree at one input and disagree at another.

For environments one can apply this result separately to supplied
assignment candidates from G to D and stack candidates from d to D.
Formal's `ModelGraphBound` concerns one graph. `ModelEnvironmentSpaceFromTable`
starts with a semantic table, and the stopped `ModelZeroEnvironmentSpace`
asks for all environment pairs at empty context and depth zero.
This cut requires no table and supplies no missing candidates. It proves
neither that a bound containing every function exists nor that the Formal
environment collection exists. No Formal definitions, earlier theorem
modules or proof traces were imported.

## Isolated comparison evidence

Base parent `0d82903a376c94240a7d4e94b98809c341434107`, tree
`e7025b77e00f58b2ef6fadc59d114b0d04b82f99`. The comparator's embedded
checkout was clean at `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
ELF build ID `70ab2d00e6d30c48ab3fd6327c20e947309faa63` and SHA-256
`d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d`
matched the [preceding record](bounded_preimage.md). Comparator and input
identities were checked before and after each invocation.

Two fresh directories under `/tmp/base-dk-functions.jWd7fwhu` each contained
one new theorem and the six unchanged package and definition files below.
The exact command in each was

```sh
/usr/bin/time -v -o usage env CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1 RAYON_NUM_THREADS=1 taskset -c 6 timeout --signal=KILL 59s prlimit --cpu=55:55 --as=2147483648:2147483648 --core=0:0 -- /data/project/run-targets/dot-252-b909a5fa.epQhLnvA/debug/cargo-mizar mizar check --package base --locked --offline --message-format json >stdout 2>stderr
```

| Directory | Private definitions | Exit | Stdout bytes | User + system s | Wall s | Peak RSS KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| initial | 3 | 1 | 146 | 0.24 + 0.19 | 0.44 | 35460 |
| correction1 | 4 | 0 | 93 | 0.26 + 0.23 | 0.50 | 35464 |

Each stdout contained one JSON line, shown in order. Both stderr streams
were empty. The CLI gave no failing step or collected-item count.

```jsonl
{"command":"check","error":"base: bounded_function_family: kernel.theorem.unproved","kind":"command_finished","schema_version":1,"success":false}
{"command":"check","error":null,"kind":"command_finished","schema_version":1,"success":true}
```

The correction named the empty-source membership law privately and
proved the two empty-carrier cases pointwise. The 1,171 bytes from the
theorem line through the LF before `proof` matched exactly.

### SHA-256

```text
97ae9155103ab3032725aea1b888233b0ae82edfaa05b0147b15966f5f8e4f61  Cargo.toml
2d9d9301273868279d116bfb1ddfb3cc16ec1493fd780af1688c00ba81cb4ef3  Cargo.lock
a86afd0159d58178b53d83e992c612f3e372a1a6a01a23de88fe833f43b1c4d3  foundation/Cargo.toml
01ba4719c80b6fe911b091a7c05124b64eeece964e09c058ef8f9805daca546b  foundation/src/lib.rs
2ccec4aa046dedb0b3b47b67d0a38837c4a8694687466b7fef136a72fc0031ae  foundation/src/relations.miz
5981a51bd130df2239ca66040e84593e65c5db8c806b26c44700c142f78c1f27  foundation/src/subset.miz
28826b2f1d46f280ccb063296ebddf12285f876c1799d3fbbbfaf90ce5c21e1c  both statements
6fb403794be70393efb023f2cb07cf4be4aec6603de987c09cd63fd4b12801d2  initial / bounded_function_family.miz
1a22350e84fc6d94b50b9cab28e8abc03c9e3a5bafebbbd7f49c129b14df34aa  correction1 / bounded_function_family.miz
e087452843f24e967dd160f4a7ea633bb78c35b4fabd186f2bff9d9fc249ce6e  initial/stdout
996867f89ad29bb9f9bd4d208dc51c2e06845fbd4eb5dc3c1258084117debf49  correction1/stdout
e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855  both stderr
```

The local archive `/tmp/base-dk-functions.jWd7fwhu/comparisons.tar.gz`
preserves both inputs, statements, commands, exits, counts, raw streams,
resource logs, identity records and manifests. Its SHA-256 is
`4ba01ced592ae87b3e25346931b6c26bad8d295b414ccb3e319141981f4dc4a1`.
