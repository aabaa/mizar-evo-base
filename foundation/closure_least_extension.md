# B45 · Least closed extension

[LeastClosedExtension](src/closure_least_extension.miz#L25-L41) is an original
Base draft for [Formal #39, item 5](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8236430648).
Its first and only isolated comparison passed. Independent review is pending.

Suppose U ⊆ V ⊆ A and c is a closure on subsets of A. Write
c_S(X) = S ∩ c(X) for X ⊆ S. If X ⊆ U and c_U(X) = X, then

> **Y = V ∩ c(X) is the least V-closed set with U ∩ Y = X.**

Here “V-closed” means c_V(Y) = Y. Neither U nor V has to be closed in A.

## Proof

The supplied graph C has subset pairs as rows, a unique value for each
subset of A, extensivity, loops at all outputs and monotonicity under
inclusion. [Availability](src/closure_least_extension.miz#L78-L95) gives
a row at every subset of V, including X and the constructed Y. This
makes the universal test for closedness at Y nonvacuous.

1. For the row X ↦ F, [take Y = V ∩ F](src/closure_least_extension.miz#L97-L136).
   Extensivity gives X ⊆ Y ⊆ V. Since U ⊆ V, the
   [trace](src/closure_least_extension.miz#L138-L163) is U ∩ F = X.
2. For any row Y ↦ G, extensivity gives Y ⊆ G. Since Y ⊆ F and
   c(F) = F, monotonicity gives G ⊆ F. Hence
   [V ∩ G = Y](src/closure_least_extension.miz#L166-L220).
3. Let [Z be any competing extension](src/closure_least_extension.miz#L224-L264)
   with row Z ↦ H. From X = U ∩ Z we obtain X ⊆ Z, so F ⊆ H.
   Intersect with V to get **Y ⊆ V ∩ H = Z**. The last equality uses
   relative closedness and allows H to be larger than Z.

## Two extensions with the same trace

Take A = {a,b,c,d}, U = X = {a}, V = {a,b,c} and c(T) = T ∪ {b,d}.
Then c_U(X) = X. The two V-closed extensions with trace X are {a,b}
and {a,b,c}. The first is least. Both omit d and therefore neither is
ambient closed.

## Scope and evidence

[B28 in #116](https://github.com/aabaa/mizar-evo-base/pull/116) gives the
restricted closure laws, ambient traces and two-stage restriction.
B45 adds the comparison with **every** relatively closed extension of a
prescribed trace. [#93](https://github.com/aabaa/mizar-evo-base/pull/93)
gives least fixed majorants on a supplied poset. Here c(X) can leave V.
[#95](https://github.com/aabaa/mizar-evo-base/pull/95) compares operators
on one poset. Only `.relations` and `.subset` are imported. The proof
uses B28’s graph convention and local membership arguments.

The screen reconciled 287 earlier attempts in 44 series, including 169
nonzero exits. No equivalent result or STOP was found. The generator,
adjoint and saturation branches stay closed. No old comparison ran.

| Item | Revision or SHA-256 |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement | `2e04b2a55cac2a13be2bbe3a01a7fce1a8ea8751f71db72e6efb5d0cbc7487d1` |
| Module | `fdb2cdda20bc80d0cc2c2181f797b8253a7fa70a4f517dd8d75ad831b9907f78` |

Run 001 used the fixed six-atom limit. Locked/offline metadata and
verification both exited 0 with empty stderr. All seven input hashes
matched before and after. Separate finite checks on labeled carriers
of sizes 0–4 covered 2,551 closures, 545,051 closed inputs across
nested subsets and 1,021,635 competing extensions, including the least
ones. In 281,897 cases there were multiple extensions. These checks
carry no proof credit.

Isolated comparison only. No change to the pin, import authority, Kernel,
TCB or admission. No combined verification or coverage claim.
