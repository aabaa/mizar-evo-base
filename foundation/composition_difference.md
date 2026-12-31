# B138 · Relation composition and difference

[CompositionDifference](src/composition_difference.miz#L41) is an original
Base result. Let $R\subseteq A\times B$ and $S,T\subseteq B\times C$.
Write $S\circ R$ for the relation obtained by following $R$ first.
The [path predicate](src/composition_difference.miz#L8) expresses membership
by a witness in $B$. Inclusion and equality are stated edge by edge.

$$
(S\circ R)\setminus(T\circ R)\ \subseteq\ (S\setminus T)\circ R.
$$

[Inclusion](src/composition_difference.miz#L67) always holds.
Take a path from $x$ through $y$ to $z$ using $R,S$.
If there is no $R,T$ path from $x$ to $z$, then $(y,z)\notin T$.
The same $y$ witnesses the right side. This direction works for
arbitrary second factors, even without the product bounds.

[Equality](src/composition_difference.miz#L108) holds for every pair of
bounded second factors when $R$ is a partial function. Take a witness
$y$ for the right side. A competing path through $v$ using $R,T$
would force $v=y$ by right-uniqueness, contradicting $(y,z)\notin T$.
Thus the original path belongs to the left side. Empty rows are allowed.

[Converse](src/composition_difference.miz#L190) requires a supplied point
$c\in C$. Suppose equality holds for **every** bounded $S,T$.
If $x$ has distinct outputs $y,v$, the bound on $R$ places both
in $B$. Use the [two single-edge relations](src/composition_difference.miz#L234)

$$
S=\{(y,c)\},\qquad T=\{(v,c)\}.
$$

The proof bounds each probe by $B\times C$ and shows that $(y,c)$
belongs to the first and is absent from the second. Consequently $y$
witnesses $(x,c)\in (S\setminus T)\circ R$, while $v$ witnesses
$(x,c)\in T\circ R$. This contradicts equality, so every row of $R$
has at most one output.

**Empty target.** If $C=\varnothing$, the only allowed factors are
$S=T=\varnothing$. Both sides are empty even for
$R=\{(x,y),(x,v)\}$ with $y\ne v$. Equality then gives no information
about right-uniqueness. This example explains the guard on reflection.

## Comparison record

The sole isolated comparison returned exit 0, JSON success and empty
stderr. It used Base `966bd357269e7e20ad62211fa444f634ef034749` and
the fixed processor recorded as `b909a5faba5cb31877c17e0d6f6359db3972eb55`
with locked, offline verification. The proof was the only root. Its two
imports, `relations` and `subset`, have no imports. All six support files
match the successful frozen B142 input and Base. All seven input hashes
were unchanged after comparison.

Source SHA-256
`2b108a67dddda7aa77696f5e1c880e595509131a334045a3b5634068e7ef93fb`.

The six-atom review was static. The command supplied no per-step trace.
This draft carries comparison evidence only. Formal admission remains on hold.
