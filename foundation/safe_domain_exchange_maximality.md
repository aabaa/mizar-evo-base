# N7M01 · Maximality after exchanging safe outputs

[SafeDomainExchangeMaximality](src/safe_domain_exchange_maximality.miz#L164-L173) ·
[Owner request, item 1](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8295957840)

**The exchanged domain is safe. It loses inclusion-maximality exactly when
another old outsider can enter because all its old partners left and it
does not collide with the inserted point.** Every removed point still
collides with the inserted point, so none can return.

## Statement

Keep the data of [Base #228](https://github.com/aabaa/mizar-evo-base/blob/261e54eaf1e88e7da897b34f27bbd3b59a76b210/foundation/src/two_output_failure.miz#L144-L151).
We have $R\subseteq A\times B$, $S\subseteq B\times C$ and
$T\subseteq A\times C$. The map $S$ is total and single-valued on $B$.
For all objects $x,c$ the fixed image satisfies

$$xTc\iff\exists b\in B\;(xRb\land bSc).$$

Every two $R$ rows indexed by $A$ agree on $B$ or are disjoint there.
Write $L(W)$ for this same law on the $T$ rows restricted to outputs in
$W$. Write $a\sim b$ when $a\ne b$ and $L(\{a,b\})$ fails.
Let $N_D(a)$ denote the points of $D$ colliding with $a$.

Take a safe $D\subseteq C$ maximal under inclusion and $p\in C\setminus D$.
The source retains $B$ for the intermediate set. It uses $K$ for the
request's removed set and $U$ for $D'$. Supply sets with exactly the members

$$K=N_D(p),\qquad U=(D\setminus K)\cup\{p\}.$$

Then $U\subseteq C$, $L(U)$ holds, and every $b\in K$ is outside $U$ with
$L(U\cup\{b\})$ false. The [exchange criterion](src/safe_domain_exchange_maximality.miz#L141-L162) is

$$U\text{ is not maximal}\iff
\exists q\in C\setminus D\quad
(q\ne p\ \land\ q\not\sim p\ \land\ N_D(q)\subseteq K).$$

For **every** such $q$, original maximality gives $N_D(q)\ne\varnothing$.
The proof carries the same witness into $K$. The partner test is pointwise,
so no set representing $N_D(q)$ is required.

## Why maximality can change

Use [#236's inclusion test](https://github.com/aabaa/mizar-evo-base/blob/edd82074d3f5e502ad135e3a84b88e94d084e7e9/foundation/src/maximal_safe_output_domain.miz#L126-L154).
It marks $a\in C$ in every extension $E\cup\{a\}$ with
$D\subseteq E\subseteq C$. The edit removes $a$ and restores it.
Taking $E=D$ tests single additions. Marking each member of any safe
superset tests ordinary inclusion-maximality. The same test with $U$ in
place of $D$ detects a failure precisely at an outsider with no partner in $U$.

Such an outsider differs from $p$ and cannot collide with it. If the
outsider had belonged to $D$, it would have been removed and would
collide with $p$. Every old partner must also have been removed, since
a surviving partner belongs to $U$. Conversely, a qualifying $q$ lies
outside $U$. Any partner in $U$ would have to be either an old survivor
or $p$, and the two collision conditions exclude both cases.

For example, on $C=\{x,p,q\}$ take image rows $\{x,p,q\}$ and $\{x\}$.
Then $D=\{x\}$ is maximal. Inserting $p$ removes $x$ and frees $q$.
Add a third image row $\{x,p\}$. The original domain, insertion and
removed set stay the same, but now $p$ and $q$ collide and $\{p\}$ is
maximal. Both examples arise from disjoint source rows by giving each
row entry its own middle point and mapping it to the indicated column.

## Inference map

Only the two shared imports enter the comparison. The proof rederives
the needed implications locally. The left column refers to the exact
parent sources linked above.

| Parent lines and conditions | Inferences in the new proof |
|---|---|
| #228 3–58, 116–129, 145 and #236 3–140, 142 | [Definitions](src/safe_domain_exchange_maximality.miz#L3-L140) and line 165 preserve the original data, row law, collision and extension tests. Lines 166–168 supply the maximal safe domain, outsider, exact partners and edit. |
| #228 152–210, 267–296, 308–335 and #236 155–349 | [Lines 174–368](src/safe_domain_exchange_maximality.miz#L174-L368) use exactness at 180 and 226–230, retaining the middle witness at 198. The source row law at 312 and agreement transfer at 358–359 justify testing separated source rows. |
| #228 468–506, 576–640, 671–762 and #236 351–509 | [Pair, Bridge and Exclude](src/safe_domain_exchange_maximality.miz#L370-L528) use both orders at 403 and 406, recover the actual pair law at 450–453, transfer the supplied edit at 490 and 502 and exclude retained collisions at 526–527. Symmetry uses Pair at 700 and 702. |
| #236 537–590, 594–683 | [Enough and MaxTest](src/safe_domain_exchange_maximality.miz#L530-L693) use Pair at 552 and old safety at 566–567 and 585. Line 621 tests insertion with no old partner. Line 683 excludes a retained partner in any marked extension. Line 692 combines the implications. |
| #236 117–133, 152–153 | [Exchange and nonreturn](src/safe_domain_exchange_maximality.miz#L706-L788) unpack exact membership at 713–721. Lines 737–742 bound the result. Lines 756–761 use original safety and Bridge. Lines 781–787 retain the inserted point and apply Exclude in the reversed order. |
| New outsider classification | [Classify](src/safe_domain_exchange_maximality.miz#L790-L881) uses the inserted point at 820, exact partners and symmetry at 824–829, then surviving membership at 838. Lines 873–878 force any remaining partner to be the inserted point and exclude it. |
| New equivalence and nonemptiness | [Criterion](src/safe_domain_exchange_maximality.miz#L883-L936) applies MaxTest to the safe result at 887–889 and Classify at 898 and 923. [OldTest through Nonempty](src/safe_domain_exchange_maximality.miz#L938-L992) apply MaxTest to the original domain at 940–944, obtain the old witness at 962–968 and retain that witness at 980–986. |

## Comparison record

The first and only locked offline comparison passed. Metadata and verification
exited 0 with empty stderr. Verification reported `success=true`. Four
snapshots agree on all seven inputs. The static check counted 227
justifications, at most six atoms each, and six explicit witnesses.
Separate finite checks evaluated all 65,536 families of rows on four
outputs. Across 64 distinct safety tables, 208 of 340 exchanges preserved
maximality and 132 lost it.

- Base `966bd357269e7e20ad62211fa444f634ef034749`
- Fixed processor `b909a5faba5cb31877c17e0d6f6359db3972eb55` by saved provenance and binary digest
- Source SHA-256 `ce64d9d8d42725009389cdf465b8729ff927e62d3a36884835ff29c82aa5b1be`

The local archive `n7m01-safe-domain-exchange-maximality.tar.gz` preserves
the source, patch, parent checks and raw result for independent review.
Review is pending. No formal admission, pin change, replay or merge.
