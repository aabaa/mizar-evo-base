# B42 · Fixed points of the squares of opposite composites

[TwoCycleFixedPoints](src/two_cycle_fixed_points.miz#L125-L177) is an
original Base draft for [Formal #39, B42](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8236430648).
The first and only isolated comparison passed.

Let f map A to B and g map B to A. Both are total and single-valued,
with graphs F ⊆ A × B and G ⊆ B × A. Write gf for g after f.
On the sets

- I = {a ∈ A | gf(gf(a)) = a},
- J = {b ∈ B | fg(fg(b)) = b},

**f restricted to I is a bijection onto J with inverse gfg restricted
to J.** It preserves and reflects both one-step fixedness and genuine
period two. The carriers can be empty and either map may have collisions.

## Six witnesses

The proof [builds two total graphs](src/two_cycle_fixed_points.miz#L1105-L1154)
by [bounded composition](src/two_cycle_fixed_points.miz#L244-L459).
In traversal order, P follows G then F, and H follows P then G.
Consequently H after F is (gf)² and F after H is (fg)².
The [fixed cuts](src/two_cycle_fixed_points.miz#L561-L575) separate I and J
inside their carriers using exactly these return paths.

The [two restrictions](src/two_cycle_fixed_points.miz#L974-L1103) are
X = F ∩ (I × J) and Y = H ∩ (J × I). For arbitrary a and b,

    (a,b) ∈ X  ⇔  (a,b) ∈ F and (b,a) ∈ H  ⇔  (b,a) ∈ Y.

Indeed, if a ∈ I then the return path at a must begin with its unique
F edge. Reversing the order of those two edges gives a return path at b.
Thus each cut retains every row on its source. Both cuts are typed total
maps. The [inverse laws](src/two_cycle_fixed_points.miz#L809-L863) give
Y ∘ X = id on I and X ∘ Y = id on J, including the exclusion of paths
with endpoints outside those diagonals.

## Distinguishing the periods

[Classify](src/two_cycle_fixed_points.miz#L865-L972) uses the original G.
For (a,b) ∈ X we have f(a) = b and g(P(b)) = a. Therefore

    gf(a) = a  ⇔  g(b) = a  ⇔  fg(b) = b.

For the last implication from right to left, P(b) = b makes the known
return edge read g(b) = a. This works even if other inputs have the same
f value. Since a ∈ I and b ∈ J, failing the respective one-step test
means having exact period two. The theorem states both biconditionals
on every X edge, which also covers every reversed Y edge.

For example, take f to be the identity on {0,1,2} and let g swap 0 and 1
and fix 2. Both squares fix all three points. The inverse on the square
fixed parts is gfg, the identity. Using g alone would exchange the two
points of period two.

## Scope and evidence

The screen covered 285 archived attempts, 297 Foundation source and note
revisions and 118 additional local inputs or fragments. All three source
files in [#114](https://github.com/aabaa/mizar-evo-base/pull/114) matched
their saved comparisons. B35 supplies the one-step argument for opposite
maps. This proof uses that argument locally at F and the constructed H,
then relates the periods under the original maps. Composition follows
[#112/B29](https://github.com/aabaa/mizar-evo-base/pull/112). No cubic
law from B30, stopped B31 chain, general iteration or natural numbers
are used. Only the parent definitions in `.relations` and `.subset` are
imported.

| Item | Identity |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement SHA-256 | `5d2865e803046b6fce7b49adc7670fd08038b10a42747c4439dfa36f28104475` |
| Source SHA-256 | `7046f293fcfec78562ff26a2c8a99f499ae9e65b0c557668517beeb218f209cb` |

Run 001 used the fixed six-atom limit. Cargo metadata and verification
ran locked and offline. Both exited 0 with empty stderr and verification
reported success. A separate read-only review reconstructed the public
claim and witnesses and matched all seven input hashes before and after.
Supplemental finite checks covered 154,649 map pairs on nested and disjoint
carriers of sizes zero through four. Both periods occurred in 9,828 cases,
including 5,184 where both maps had collisions.

This result covers the isolated draft only. No prior comparison was
replayed. No admission, coverage credit, pin, Kernel/TCB or HOLD change.
