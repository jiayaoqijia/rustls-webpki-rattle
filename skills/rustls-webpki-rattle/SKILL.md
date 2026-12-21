---
name: rustls-webpki-rattle
description: "Use for comparing ASCII DNS names from certificate SANs in Rattle or proving contracts about one DNS-ID or a list of dNSName entries."
license: GPL-3.0-only
---

# DNS name matching in Rattle

Use this unaudited research library only for the name comparison step. A positive result establishes nothing
about path validation, signatures, name constraints or certificate acceptance.

## Inputs

Follow the [quickstart](../../README.md#quickstart) on x86-64 Linux with AVX2. The dependency is
`@rustls_webpki_rattle//webpki`. Supply a reference chosen by the client and previously extracted dNSName byte
slices. Handle IDNA, IP addresses and non-DNS identifier types elsewhere. Never treat a malformed certificate
as a successful parse.

Use `presented_id_matches_reference_id(shown, expected, allow_underscores)` to distinguish `Ok(true)`,
`Ok(false)` and `Err(MalformedDnsIdentifier)`. Use `verify_dns_names(expected, names, allow_underscores)` for the
list operation. The reference comes first in the list call. Use false for the LDH profile and true to reproduce
webpki's underscore extension. Do not strip dots or expand wildcard labels yourself.

## Proofs

Use `Rattle.webpki.specs.Matches` for a pair, `WellFormed` for input validity and `Any` for a list.
The [two-entry example](../../example/src/main.rt) unfolds `Any` to prove a disjunction of the pair predicates.
Run the normal `bazel build //...` and the pinned oracle comparison described in the README after editing.
