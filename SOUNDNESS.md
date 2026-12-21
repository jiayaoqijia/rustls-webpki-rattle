# Scope of verification

This library takes one reference DNS name and either one presented name or a list of DNS names. It receives
the bytes *after* extraction of dNSName values from an X.509 subjectAltName extension. It never sees a certificate.
All source-level claims concern x86-64 Linux and Rattle's execution model.

## What to compare with the standards

[RFC 5280 §4.2.1.6](https://www.rfc-editor.org/rfc/rfc5280.html#section-4.2.1.6) defines dNSName as an IA5String
and describes its syntax. [RFC 6125 §6.4](https://www.rfc-editor.org/rfc/rfc6125.html#section-6.4) described an
earlier matching policy. Its successor [RFC 9525 §6](https://www.rfc-editor.org/rfc/rfc9525.html#section-6) requires
a wildcard, when supported, to occupy the entire leftmost label. The formal model covers this ASCII DNS comparison
step and the search through presented DNS names. No component chooses the reference identifier for the application.

In [the model](webpki/specs/Lib.antt), `labels` checks the prefix state after all bytes. A dot terminates a
nonempty label without a final hyphen. A nondot extends the current label if the byte is allowed and the width
remains at most 63. The final label must contain a nondigit. The maximum raw input length, final numeric rule
and requirement for two labels after a wildcard follow webpki's policy. The caller may enable its underscore
extension. These are explicit profile decisions. There is no Unicode processing or validation of A-label encoding.

`Reference` permits one trailing dot by removing it before the label check. `Presented` permits one initial
`*.` by checking the remaining labels and requiring that discarding their first label leaves a nonempty suffix.
Other asterisks fail the ordinary label grammar. The comparison uses Rattle's `SameButCase` predicate, which
requires equal byte counts and equality of the ASCII-lowercased bytes at every position. In a wildcard match,
only the suffix after the first dot of the reference participates. Since both inputs are valid, this removes
one complete nonempty label. A reference without a separator yields an empty suffix, which cannot equal the
required multi-label body.

## Contracts and proofs

The [pair contract](webpki/src/lib.rt) is exhaustive. Its three biconditionals characterize a match, a valid
mismatch and a malformed input. `Any` is a disjunction over the list of presented names with the empty list
defined as false. A list succeeds exactly when there is a matching pair. This handles malformed entries without
allowing one to hide a subsequent valid match.

The [invariants](webpki/proofs/Invariants.antt) tie the mutable parser state to the prefix already scanned, prove
the width bound needed for increment, and preserve the exact suffix while the search skips bytes. During list
iteration, the proposition that some remaining entry matches is equivalent to the original proposition until a
match is returned. The [example](example/src/main.rt) proves the result equals the disjunction for two arbitrary
input entries with the underscore extension disabled.

## Limits and trust

A proof of equality with the model relies on human review of that model. Trust also extends to Rattle's front end,
execution model and standard library, AnTT checker, build system and caches, toolchain and machine. See
[Rattle's threat model](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/docs/THREAT_MODEL.md).
Resource exhaustion falls outside totality. Console output, the runtime assertions, Rust harnesses and reported
timings are outside the functional proof. Comparison with Rust establishes agreement only for the tested answers.

There is no proof of trust, signature validity, path construction, issuer constraints, revocation, validity dates,
IDNA processing or application policy. Nothing here establishes that a connection is secure. Follow the
[quickstart](README.md#quickstart) to check the normal build. A development trial gives no final verdict.
