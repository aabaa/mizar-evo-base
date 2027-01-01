# EX3 · Forced membership and a supplied least repair

[ForcedRepair](src/forced_repair.miz#L65) fixes a relation $R$ and two
domains $X,Y$. Write $xRy$ for `ordered_pair(x,y) in R`. An **old gap**
is an output reached from both $X$ and $Y$ with no source common to the
two domains reaching it. This test stays fixed throughout. A repair
covers every old gap, possibly with a different source at each gap.

Assume the candidate pool $A$ is itself a repair. Compare all supplied
repairs $V\subseteq A$. In particular, $A$ is an allowed choice.

## Which points are forced?

For $a\in A$, every allowed repair contains $a$ iff some old gap $y$
satisfies

$$
aRy \quad\land\quad
\forall x\,((x\in A\land xRy)\Rightarrow x=a).
$$

The [comparison predicates](src/forced_repair.miz#L45) test every
supplied $V$ and explicitly include the point conditions
$D_d(x)\iff x\in A\land x\ne d$ for $d\in A$. A successful $D_d$
contains $a$ exactly when $a\ne d$, and contains $U\subseteq A$
exactly when $d\notin U$. These tests express the corresponding
deletions even when no set representing a deletion has been supplied.
The proof never infers that such a set exists. Restricting the comparison
to an arbitrary list of supplied sets alone could make a point appear
forced just because an alternative was left off the list.

* [Necessity](src/forced_repair.miz#L122). If $D_a$ covered every old
  gap, it would be a successful choice missing $a$. Hence there is an
  old gap with no reaching source satisfying $D_a$. Coverage by $A$
  supplies a source there, so it must be $a$. The range guard on $y$
  follows already from the original hit in $X$.
* [Sufficiency](src/forced_repair.miz#L175). Any allowed $V$ supplies
  a source at this gap. The [witness split](src/forced_repair.miz#L81)
  puts that source either in $D_a$ or at $a$ itself. Only the latter is
  possible, so $a\in V$. The same gap defeats $D_a$, and each $D_d$
  with $d\ne a$ retains $a$.

## When is a supplied repair least?

Assume also $U\subseteq A$ and $U$ covers every old gap. Then

$$
U\text{ is included in every allowed repair}
\iff \forall a\in U,\ a\text{ is forced}
\iff \forall a\in U,\ a\text{ is the sole source in } A
\text{ at some old gap}.
$$

[The proof](src/forced_repair.miz#L239) passes from inclusion to
membership and back for both kinds of comparison, then applies the
point result using $U\subseteq A$. Coverage by $U$ makes this lower
bound itself a repair. With no old gaps every deletion works, no point
is forced, and only an empty supply can be least. The theorem makes
no existence or minimum-cardinality claim.

## Comparison with prior obligations

Take $X=\{p\}$ and $Y=\{q\}$, where distinct $p,q$ each reach both
$s,t$ and no other outputs. In $A=\{a,b,c\}$, let $a$ reach both,
$b$ only $s$, and $c$ only $t$. All inputs are distinct and $s\ne t$.

* [#157](https://github.com/aabaa/mizar-evo-base/pull/157) tests
  irredundancy **inside** a successful $U$. Here $U=\{a\}$ is
  irredundant, yet $V=\{b,c\}$ repairs both gaps without $a$. EX3
  tests exclusivity in $A$ and compares even incomparable repairs.
  At $U=A$ the least criterion reduces to the internal test. That
  specialization was excluded as a separate target.
* GX01 tests a single incoming source against all private gaps of one
  outgoing member. Neither $b$ nor $c$ alone can replace $a$ here.
  They can jointly cover the two gaps, so even the absence of a
  successful single replacement in $A$ does not force $a$.

If instead the pool is $\{a,b\}$, only $a$ reaches $t$ in the pool.
Then $\{a\}$ is least even though the pool has a redundant member.

The saved #157 source matched `5ddb06f` and the successful comparison.
GX01 matched the stopped `RepairExchange` draft and its saved
`kernel.theorem.unproved` result. Its STOP remains in force. Neither
prior proof was imported or replayed.

## Local verification

The first and only `mizar verify --locked --offline --message-format json`
comparison exited 0 with success, null error and empty stderr. The seven
frozen files were the two Cargo manifests, lockfile, Foundation `lib.rs`,
unchanged `relations.miz` and `subset.miz` leaves, and `forced_repair.miz`.
All seven hashes and the executable hash stayed unchanged. Static review
counted 62 justifications with at most six atoms each. Admission remains
pending.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Source | `b96aeea77c1c5522ec05a4083507d84bcea01eeaa69dbab4fb026468c4aae4ae` |
| Raw stdout | `afc48738041d7bd38fbf66dbd3df24abc25ff6da99d6cf67048abfedf5dc97d7` |

A separate finite check enlarged both domains directly and enumerated
all allowed subsets for input and output sizes zero through three.
Across 689 relations it checked 450,340 points and 960,064 supplied
repairs. All agreed, including 29,532 irredundant repairs that were
not least and 8,352 nonempty least repairs strictly smaller than $A$.
