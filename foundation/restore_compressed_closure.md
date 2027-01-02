# N9M09 · Restoring a compressed closure with one point

[RestoreCompressedClosure](src/restore_compressed_closure.miz#L60-L64)
fixes a relation $R$. Let $A=U'\subseteq U$, $B=V'\subseteq V$,
$W=U\cup V$ and $W'=A\cup B$. For a specified $x\in W\setminus W'$,

$$
C(W'\cup\{x\})=C(W)
\quad\Longleftrightarrow\quad
\forall y\;\bigl((S_{W'}(y)\land\neg S_W(y))\Rightarrow\neg xRy\bigr).
$$

Here $uRy$ means $\langle u,y\rangle\in R$. An attribute $y$ is common
to $T$ when $S_T(y)\iff\forall u\in T\;uRy$. A point $z$ belongs to
$C(T)$ when $\forall y\;(S_T(y)\Rightarrow zRy)$.
[The predicates](src/restore_compressed_closure.miz#L6-L58) express
unions by their rows and compare closures at **all** objects $z$.
Returning $x$ changes only the input. No edge is added or removed.

For example, take $U=\{p,q\}$, $V=\{p,r\}$ and $A=B=\{p\}$.
Suppose $p$ holds both $a,b$, $q$ holds only $a$ and $r$ holds neither,
with no other attributes on these rows. Both attributes become common.
Returning $q$ removes the test for $b$ but leaves $a$ common, so $r$
still fails. Returning $r$ removes both tests and restores the closure.

## Why the criterion works

Write $T=W'\cup\{x\}$. [ReturnTest](src/restore_compressed_closure.miz#L157-L165)
gives $S_T(y)\iff S_{W'}(y)\land xRy$.

* **Necessity.** Suppose the closures agree. Every original row belongs
  to $C(W)$, hence to $C(T)$, so it must hold every attribute common
  to $T$. Thus $S_T(y)\Rightarrow S_W(y)$. If $x$ held even one newly
  common attribute, it would remain common to $T$, contradicting this
  implication. See [Recover](src/restore_compressed_closure.miz#L209-L242)
  and [Necessary](src/restore_compressed_closure.miz#L290-L306).
* **Sufficiency.** If $x$ lacks every newly common attribute, each
  attribute common to $T$ was common to $W$. Every old closure point
  therefore passes the tests for $T$. Conversely, the subset conditions
  and $x\in W$ preserve every old test on $T$, so every point of $C(T)$
  lies in $C(W)$. See [Sufficient](src/restore_compressed_closure.miz#L308-L325),
  [Preserve and Smaller](src/restore_compressed_closure.miz#L167-L207)
  and [Equality and Lift](src/restore_compressed_closure.miz#L244-L288).

[NoLoss](src/restore_compressed_closure.miz#L327-L352) also proves that
failure leaves an actual old closure point outside the restored closure.
No prior loss or success of either separate compression is assumed.
The groups may overlap. A row retained by either group is ineligible.
If $W'$ is empty it shares every attribute. If there are no newly common
attributes, every eligible row succeeds.

## Prior results used

This original Base candidate follows the owner’s N9M09 request. The
isolated source imports only relations and subset. It derives the needed
parts of the two prior proofs locally.

* [#199, Sharing](https://github.com/aabaa/mizar-evo-base/blob/09cf89a17641126540baae272cb1ebc1a585bc1c/foundation/src/input_union.miz#L93-L143)
  identifies sharing on a union with sharing on both groups.
  [Sharing](src/restore_compressed_closure.miz#L71-L117) substitutes the
  membership disjunction for the supplied union law. [Own](src/restore_compressed_closure.miz#L119-L139)
  applies it to $U,V$ to test original rows. Recover combines those rows
  back into joint sharing. ReturnTest applies it to $A,B$ in both directions.
* [#253, Own through Equality](https://github.com/aabaa/mizar-evo-base/blob/9ffd263060ad07c1a5b57791b1759bc71b278408/foundation/src/input_compression.miz#L126-L289)
  reverses test inclusion and point inclusion. Recover specializes its
  Criterion to the returned input. [Restriction](src/restore_compressed_closure.miz#L141-L155)
  applies separately to $A$ and $B$ in Preserve. Smaller and Lift transfer
  point tests in opposite directions, and Equality combines the inclusions.
  The [loss witness argument](https://github.com/aabaa/mizar-evo-base/blob/9ffd263060ad07c1a5b57791b1759bc71b278408/foundation/src/input_compression.miz#L503-L524)
  supplies the last implication via NoLoss.

## Comparison status

The sole locked, offline comparison on Base
`966bd357269e7e20ad62211fa444f634ef034749` with processor
`b909a5faba5cb31877c17e0d6f6359db3972eb55` passed with exit 0 and
empty stderr. All seven input hashes remained unchanged. The structural
check counted 77 justifications with a maximum of six atoms. A separate
finite check covered 2,819,304 candidate returns. Independent audit is
pending. No admission or pin change was made.
