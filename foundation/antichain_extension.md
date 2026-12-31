# W32 · Extending an antichain

[AntichainExtensionAndMaximality](src/antichain_extension.miz#L74) is an
original Base result. Let $R$ be a partial order on $A$ and let $C$ be an
antichain in $A$. Two points are comparable if either ordered pair belongs
to $R$.

* For $x\in A$ outside $C$, adjoining $x$ preserves the antichain property
  exactly when $x$ is incomparable to every member of $C$.
* $C$ is maximal under inclusion exactly when every point of $A$ is
  comparable to some member of $C$.

## Membership and maximality

[MemberWithDef](src/antichain_extension.miz#L33) tests $u\in D$ or $u=x$.
[ExtensionDef](src/antichain_extension.miz#L39) requires any two comparable
points passing this test to be equal. No set constructor is needed.

[MaximalDef](src/antichain_extension.miz#L55) ranges over all
$C\subseteq D\subseteq A$ and $x\in A$. If the extension passes the
antichain test, it requires both $D\subseteq C$ and $x\in C$. This is
inclusion maximality. Every represented extension contains $C$ and lies
in $A$. Conversely, any proper antichain superset $D$ is represented by
taking a point $x$ of $D$ outside $C$. The test then describes exactly
$D$. An empty carrier has no proper extension and satisfies both criteria
vacuously.

## Proof

For a new point $x$, comparability with an old point would force equality,
contradicting freshness. Conversely, in a comparable pair of the extension,
two old points agree by the original antichain property. If either point
is $x$, incomparability rules out an old point at the other end.

For maximal $C$, an old point is comparable to itself by reflexivity.
A point with no comparable member would therefore be new and could be
adjoined by the first result. Taking $D=C$ contradicts maximality.
Conversely, each point of an arbitrary antichain extension has a comparable
witness in $C$. Both lie in the extension, so they coincide. This puts
all of $D$ and the marked point back in $C$.

## Local comparison

Base `966bd357269e7e20ad62211fa444f634ef034749` supplies ordered pairs,
Cartesian product and inclusion through [relations](src/relations.miz)
and [subset](src/subset.miz). These are the only imports. The nine local
definitions are predicates. The isolated package contained the new module
and the six unchanged M16 support files.

The fixed `b909a5faba5cb31877c17e0d6f6359db3972eb55` processor with its
six-atom limit ran `mizar verify --locked --offline --message-format json`
once. It exited 0 with empty stderr and the following stdout.

```json
{"command":"verify","error":null,"kind":"command_finished","schema_version":1,"success":true}
```

| Unchanged input | SHA-256 |
| --- | --- |
| W32 source | `73d6241222b6799f32e37a6774371a7aec05bc36c138564f42fda73a1e937543` |
| M16 executable | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |

This is local comparison evidence. Formal admission remains pending.

W11 was screened out before comparison. The stopped B89
`RowInclusionReflection` already states the exact image-reflection
equivalence in its second conjunct. Its local image and exclusion
constructors are absent from the Base inputs. B89 was left closed.
