# Which partners survive a forbidden interval?

[ForbiddenPartnerInterval](src/forbidden_partner_interval.miz#L197) is the
N11M13 Base candidate. Fix three nonempty closed intervals $I,J,K$ in a
total order on $A$, with no common point. Fix $p\in A$ whose partners
form a nonempty interval $[L,R]$. A partner $q\in A$ hits each interval
that $p$ misses. Only $q$ must avoid the supplied $F=[C,D]$, where $C\le D$.

The allowed partners are the **disjoint union** of
$\{q\in[L,R]:q<C\}$ and $\{q\in[L,R]:D<q\}$. Every allowed partner differs
from $p$. The source uses `R` for the order and `u,v` for $L,R$.

| Nonempty parts | Necessary and sufficient condition | Allowed witnesses |
| --- | --- | --- |
| Neither | $C\le L$ and $R\le D$ | None |
| Left only | $L<C$ and $R\le D$ | $L$ |
| Right only | $C\le L$ and $D<R$ | $R$ |
| Both | $L<C$ and $D<R$ | $L$ and $R$, distinct |

A single surviving side can contain many points. For example, on the
integers take $p=0$ and $[0,0],[1,5],[2,6]$. The partner interval is
$[2,5]$. Banning $[3,4]$ leaves exactly $2$ and $5$. Banning $[4,5]$
leaves $2$ and $3$ on the left. Banning $[2,3]$ leaves $4$ and $5$ on
the right. Banning $[2,5]$ leaves no partner.

## How the earlier results enter the proof

The isolated comparison uses six Base support files and this module.
The two published sources matched their respective passing inputs byte
for byte. The proof derives the needed steps locally.

* [Base #247, lines 225–233](https://github.com/aabaa/mizar-evo-base/blob/f41adb069b492fb6a8c2ff6ce12c72553e42c6fe/foundation/src/two_point_interval_partner_uniqueness.miz#L225-L233)
  uses a total order, three closed intervals with ordered carrier endpoints,
  minimum hitting number two and a partner for the prescribed $p\in A$.
  Its single and double miss cases supply the largest missed lower endpoint
  and smallest missed upper endpoint. Here the supplied interval gives
  exactly the ordered endpoints and `partner_law` fields of `partner_span`
  (parent lines 150–155 and 166–180, local lines 95–108 and 253–262).
  [First and Last](src/forbidden_partner_interval.miz#L265) specialize the
  law at the two endpoints as in parent lines 986–1009. Lines 289–306 use
  $L$ with $p$ to establish two hits. The no-common-point premise excludes
  one hit. No uniqueness hypothesis is needed.
* [Base #239, lines 138–144](https://github.com/aabaa/mizar-evo-base/blob/49adf031e7dabcde67c7f63401850ab6f3262958/foundation/src/specified_point_three_intervals.miz#L138-L144)
  gives the exact partners under those closed interval, order, prescribed
  point and minimum-two conditions. Its definitions at lines 6–40, 48–54,
  83–109 and 119–137 appear locally at lines 6–46 and 49–93.
  [NoTriple and Miss](src/forbidden_partner_interval.miz#L313) ensure at
  least one missed interval. [Every](src/forbidden_partner_interval.miz#L334)
  derives parent lines 951–1007. Membership in all missed intervals
  recovers carrier membership, is equivalent to coverage on the carrier
  and rules out $q=p$.

[Split](src/forbidden_partner_interval.miz#L409) uses #239 at lines
415–428 and #247 at lines 430–434 to identify the remaining intersection
with $[L,R]$. Lines 436–485 remove $F$ pointwise and exclude $p$.
If $C\nleq q$, totality gives $q\le C\le D$, so the two parts are disjoint.

[LeftTest](src/forbidden_partner_interval.miz#L509) and
[RightTest](src/forbidden_partner_interval.miz#L540) show that a left
point forces $L<C$ and a right point forces $D<R$. The converse witnesses
are the endpoints themselves. [Lines 573–622](src/forbidden_partner_interval.miz#L573)
prove they are allowed and that equality would put one point on both
sides. [Lines 625–688](src/forbidden_partner_interval.miz#L625) connect
existence on either side to actual solutions and prove the four
equivalences. The argument covers ties, singletons and disjoint intervals
without density, successors or predecessors.

## Comparison record

The first and only locked offline comparison returned exit 0, success
and empty stderr. Base was `966bd357269e7e20ad62211fa444f634ef034749`
and the processor was `b909a5faba5cb31877c17e0d6f6359db3972eb55`.
All seven inputs and the processor retained their hashes. The structural
check counted 101 justifications with at most six atoms. Module SHA-256
was `a1e88ce616ef19d73de2e33ed90aa9306c706b6665971f304835a8b3f4cc6bd5`.

Supplemental enumeration on chains of sizes 1 through 8 found 167,112
eligible prescribed-point cases. Across 5,268,648 forbidden intervals
there were 1,777,776 empty results, 1,708,212 left only, 1,708,212 right
only and 74,448 with both sides. The comparison is closed. Independent
review remains pending. No admission, pin change or merge.
