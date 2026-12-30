# An endomap with t³ = t

[TriplyStableEndomap](src/triply_stable_endomap.miz#L123-L152) is an original
Base Draft for [B30](https://github.com/aabaa/mizar-evo-formal/issues/39#issuecomment-8219723918).
For a total map t on any set D, assume **t³ = t**. Write I = t[D].
The theorem constructs two graphs and proves

* S = t² is a total endomap of D with S² = S.
* **S[D] = I = Fix(S)**.
* R = t ∩ (I × I) is a total endomap of I with **R² = id on I**.

Each map has a product bound on every member, an output for every
input and at most one output per input. The cubic equation identifies
the edges of t with the endpoints of three consecutive edges in both
directions. The restriction keeps exactly the rows with input in I.
Both composite tests quantify over all pairs of objects.

## Proof

[Construct S](src/triply_stable_endomap.miz#L222) by separating the
two-step paths in D × D. Totality supplies a second step and
single-valuedness determines both the intermediate point and the output.

[Take c in I](src/triply_stable_endomap.miz#L759), say t(a) = c.
The cubic equation gives a path a → b → y → c. Uniqueness at a forces
b = c. Thus c → y → c and S(c) = c.

[Every output of S](src/triply_stable_endomap.miz#L879) is an output of
t by the last edge. Conversely each c in I is its own preimage under S.
This proves equality of the images. The same loop shows I ⊆ Fix(S),
and every fixed point of S is an output of S. Since S fixes every one
of its outputs, S² = S.

[Cut t to I × I](src/triply_stable_endomap.miz#L611). Outputs of t
always belong to I, so each input in I keeps its unique output.
For a retained edge x → y the two-step return at x must start with
this edge. Hence [y → x is retained too](src/triply_stable_endomap.miz#L1035).
Every input in I has a return path, and functionality forces every
two-step path to end at its start. This proves both inverse equations
with the same graph R. The [two witnesses](src/triply_stable_endomap.miz#L1189)
require no choice of an element of D, so the argument includes D empty.

For example, let t swap 0 and 1 and send 2 to 0. Its square fixes 0
and 1 and sends 2 to 1. Here t³ = t, t² ≠ t and t has no fixed points.
The restriction to the proper image {0,1} is the swap.

## Dependencies and comparison

The [loop criterion](src/triply_stable_endomap.miz#L545) uses the
argument of [#90](https://github.com/aabaa/mizar-evo-base/pull/90)
at `5745045` on S. Only the invariant-row argument of
[#103](https://github.com/aabaa/mizar-evo-base/pull/103) at `c298a56`
applies to t. Its idempotence hypothesis is absent here. The composition
and inverse arguments use local proof blocks from B15 at `64b5ab2`
and B17 at `38052bc`. All are proved within the new theorem.
The only imports are `.relations` and `.subset`.

The local screen covered 272 saved Base attempts in 29 series and 287
Foundation source and note revisions. No equivalent result or stopped
target was found. The isolated input contained the new source and six
unchanged files from Base `966bd357269e7e20ad62211fa444f634ef034749`.

| Frozen item | Value |
| --- | --- |
| Processor | `b909a5faba5cb31877c17e0d6f6359db3972eb55` |
| Comparator SHA-256 | `d4f752059d3ae98b2dff32e336921e0898db7e2ed8a49cb0fcd8860c8b4df03d` |
| Public statement SHA-256 | `1e6316b186fecdd13124194d245c53f971a63a6f1c28bd4d57627729403d8df8` |
| Source SHA-256 | `63c1050c2e0166bff41b09ae0a1c8a3ca9fdc7d46da2171d2615ff6db41a1f1c` |

Run 001 was the sole comparison. Locked offline Cargo metadata matched
the saved template for local Base 0.1.0 with no dependencies. The fixed
comparator ran with `mizar verify --locked --offline --message-format json`
and the unchanged six-atom limit. Both commands exited 0 with empty
stderr. The verifier reported success. A separate saved-data audit
reconstructed the public formula and checked the witnesses, hashes,
commands and raw result.

Independent finite checks covered all 50,070 endomaps on carriers of
sizes 0 through 6. Of 6,788 satisfying the cubic equation, 5,479 were
nonidempotent. The counts by image size agree with choosing the image,
an involution on it and arbitrary outputs in it for the remaining inputs.
These checks carry no proof credit.

Local comparison only. No retry, old test replay, full run, merge,
ordinary admission or coverage claim. Formal #435, Kernel, TCB, pins,
signatures and all prior STOP and HOLD decisions remain unchanged.
