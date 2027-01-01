# M06 · When two unions have the same upper bounds

[CommonUpperBoundsOfRepresentatives](src/common_upper_bounds.miz#L84-L93)
is an original Base candidate for
[Formal #39, M06](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8289254809).

Fix a partial order on $A$ and supplied subsets $U,V,W,X$ with respective
least upper bounds $p,q,r,s$. No component has to contain its representative.
An empty component still requires its supplied least upper bound.

Write $B(U,V;z)$ for the test that $z$ belongs to $A$ and bounds every
member of $U$ or $V$. Write $C(p,q;z)$ for $z\in A$, $p\le z$ and $q\le z$.
These are predicates on objects. The proof constructs neither unions
nor sets of bounds.

$$
\bigl(\forall z\;[B(U,V;z)\iff B(W,X;z)]\bigr)
\quad\Longleftrightarrow\quad
\bigl(\forall z\;[C(p,q;z)\iff C(r,s;z)]\bigr).
$$

Under either condition, a supplied $t$ is a least upper bound of one
union exactly when it is a least upper bound of the other. For example,
given leastness on the left, apply the equality at $t$ to get the right
bound. Every competing right bound $z$ is a left bound, so $t\le z$.
The reverse uses the same argument. Antisymmetry therefore forces any
separately supplied least upper bound to equal $t$. The criterion itself
also applies when there is no least upper bound.

## Use of Base #179

The fixed parent is [UnionBoundCompression, 82ee6415](https://github.com/aabaa/mizar-evo-base/blob/82ee6415762416850181264331695106658099ef/foundation/src/bound_compression.miz#L88-L98).
Its two-sided test requires a partial order, two subsets of the carrier
and one supplied least upper bound per subset. M06 supplies these data
first for $(U,V,p,q)$ and then for $(W,X,r,s)$ at lines 95–96 and 273–277.
The seven-file comparison has room for one new article. It derives the
needed test locally, with only the relations and subset imports.

| #179 lines | M06 lines | Argument used |
| --- | --- | --- |
| 3–53 | [3–53](src/common_upper_bounds.miz#L3-L53) | Same imports and six definitions through `UnionLubDef`. |
| 104–106, 108–173 | [97–167](src/common_upper_bounds.miz#L97-L167) | Extract transitivity. Generalize `Split` over both families. A point violating a component bound violates the union test. |
| 175–217 | [169–211](src/common_upper_bounds.miz#L169-L211) | `Compress` uses leastness in one direction. Transitivity carries a failure back to the supplied representative in the other. |
| 219–231, 288–298 | [213–238](src/common_upper_bounds.miz#L213-L238) | Apply `Compress` to each side of `Split` and retain the carrier guard in `pair_upper`. |
| 95–96 | [280–338](src/common_upper_bounds.miz#L280-L338) | Instantiate the derived `Test` twice at the same point, then pass from pointwise equivalence to equality of the predicates in both directions. |
| 47–53, 300–349 | [340–387](src/common_upper_bounds.miz#L340-L387) | Use the candidate and competitor argument of `Join` to transfer leastness across equal predicates. No join is assumed. |

## Why domination is only sufficient

[Inherit](src/common_upper_bounds.miz#L240-L271) uses transitivity.
If each of $p,q$ lies below at least one of $r,s$, every common upper
bound of $r,s$ also bounds $p,q$. The two choices are independent.
[Sufficient](src/common_upper_bounds.miz#L389-L405) applies this twice and
uses the criterion to conclude equality for the unions.

For the converse, take the four-element diamond with bottom $0$,
incomparable middle points $a,b$ and top $1$. Use the four singleton
families with representatives $(a,b)$ and $(0,1)$. Both pairs have
exactly the upper bound $1$, yet $1$ lies below neither $a$ nor $b$.
