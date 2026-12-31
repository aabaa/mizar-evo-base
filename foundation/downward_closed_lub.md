# B77 · Least upper bounds in a downward closed subset

[DownwardClosedLub](src/downward_closed_lub.miz#L48) is an original Base
draft for [Formal #39, B77](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8246704544).

Let $(D,\le)$ be a partial order and $U\subseteq D$ downward closed.
Fix $x,y\in U$. Write $B_A=\{z\in A:x\le z\land y\le z\}$.
The restricted order uses the same comparisons with both endpoints in
$U$, so $B_U=B_D\cap U$.

## Restriction

Suppose $s=\sup_D\{x,y\}$ exists. Then

$$
B_U\ne\varnothing \quad\Longleftrightarrow\quad s=\sup_U\{x,y\}.
$$

[Choose any](src/downward_closed_lub.miz#L125) $b\in B_U$.
Since $b\in B_D$, global leastness gives $s\le b$. Downward closure
puts $s$ in $U$, so $s\in B_U$. Every member of $B_U$ also competes in
$D$, hence lies above $s$. In the reverse direction, $s$ itself
[witnesses](src/downward_closed_lub.miz#L160) that $B_U$ is nonempty.

The location of $b$ matters. If $x,y$ are incomparable and both lie
below a third point $s$, the lower set $\{x,y\}$ has no common upper
bound in it even though the three-point order has the join $s$.

## Lifting a restricted least upper bound

Suppose instead that $s=\sup_U\{x,y\}$. Require

$$
\forall z\in B_D\setminus U,\qquad s\le z\ \lor\ z\le s.
$$

[For any global upper bound](src/downward_closed_lub.miz#L199) $z$
in $U$, restricted leastness gives $s\le z$. Outside $U$, the alternative
$z\le s$ would put $z$ in $U$ by downward closure. Thus $s\le z$ in
either case, proving $s=\sup_D\{x,y\}$. A linear order satisfies the
condition. Only comparisons with $s$ are needed.

For a counterexample, take four distinct points with exactly the strict
comparisons $x<s$, $y<s$, $x<t$, $y<t$. The lower set $U=\{x,y,s\}$
has $B_U=\{s\}$. Globally $B_D=\{s,t\}$ has no least element.
Even pairwise comparability among outside upper bounds would hold here,
since $t$ is the only one. It is incomparable with $s$.

## Comparison scope

The static screen covered 313 earlier comparisons in 70 series.
RestrictedOrderTests concerns the restricted graph. CofinalBounds changes
the input family. ClosureFixedBounds (#93) compares closure images on a
fixed set. B77 keeps both the pair and its candidate unchanged. No
closure map, fixed set construction, generator comparison (#99 STOP) or
intersection of least extensions (B58 STOP) enters the proof.

Finite checks used the induced relation on every lower set of all 4,474
labeled partial orders of sizes zero through five. Among 398,911 ordered
pair cases, the guarded lift applied in 293,545 and the unguarded lift
failed in 3,084. These checks supplement the proof.

| Local comparison 001 | Record |
| --- | --- |
| Base | `966bd357269e7e20ad62211fa444f634ef034749` |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Statement SHA-256 | `51a59ff946f60aea954eede6a24a9bcb84f37e477df59bc06fd9144ced45bc63` |
| Module SHA-256 | `7e2f999f4dc64faf7e736ed60d8a4d385b380b78aadea57a2eeb49bb15c0feac` |
| Locked offline metadata and verification | Both exited 0 with empty stderr. Verification returned `success=true`. |

The sole scoped comparison preserved all seven inputs and the fixed
six-atom limit. Local draft pending independent review. No prior proof
replay, formal acceptance, pin, signature, Kernel or TCB change.
