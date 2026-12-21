<p align="center">
  <img src="docs/logo.svg" width="112" alt="A wildcard and two labels above a check mark" />
</p>

<h1 align="center">rustls-webpki-rattle</h1>

<p align="center">
  <strong>Certificate DNS name matching with machine-checked acceptance and rejection rules</strong><br />
  A partial Rattle port of <a href="https://crates.io/crates/rustls-webpki/0.103.17">rustls-webpki 0.103.17</a>
</p>

<p align="center">
  <a href="#formal-verification"><img alt="Proofs checked" src="https://img.shields.io/badge/proofs-checked-brightgreen" /></a>
  <img alt="No unsafe code" src="https://img.shields.io/badge/unsafe-none-brightgreen" />
  <img alt="No axioms" src="https://img.shields.io/badge/axioms-none-brightgreen" />
  <a href="#tests"><img alt="18,996 checks passed" src="https://img.shields.io/badge/checks-18%2C996-blue" /></a>
  <img alt="Linux x86-64" src="https://img.shields.io/badge/platform-Linux%20x86--64-blue" />
  <a href="LICENSE"><img alt="GPL-3.0-only" src="https://img.shields.io/badge/license-GPL--3.0--only-a42e2b" /></a>
  <a href="#security"><img alt="Research, unaudited" src="https://img.shields.io/badge/status-unaudited-orange" /></a>
</p>

<p align="center">
  <a href="#quickstart">Quickstart</a> · <a href="#formal-verification">Proofs</a> ·
  <a href="#design">Design</a> · <a href="#api">API</a> · <a href="#tests">Tests</a> ·
  <a href="#benchmarks">Benchmarks</a> · <a href="#use-it-with-an-ai-model">AI skill</a> · <a href="#faq">FAQ</a>
</p>

> [!WARNING]
> This is unaudited research built with a preview compiler. Do not use it in production.
> This library only compares names. A match provides no evidence that a certificate is trusted or valid.

A certificate may present `example.test` and `*.example.test`. Which one covers `WWW.example.test.`?
The wildcard covers the one extra label, and the final dot is allowed on the client's reference name.
Neither entry covers `deep.www.example.test`.

The [example](example/src/main.rt) proves that for any two entries the list check succeeds exactly when the
first or the second entry matches. The caller supplies already decoded DNS names as byte slices.

```rust
use webpki::verify_dns_names;

fn accepted(expected: &[u8], first: &[u8], second: &[u8]) -> bool {
    verify_dns_names(expected, &[first, second], false)
}
```

| Claim | Evidence |
|:--|:--|
| Each pair returns exactly the specified match, mismatch or malformed result | **Proved** |
| The list succeeds if and only if at least one entry matches | **Proved** |
| The functions terminate without panicking or reading out of bounds | **Proved** under Rattle's model |
| Agreement on acceptance with rustls-webpki 0.103.17 | **Tested** on 18,988 pairs |
| Time per list lookup | **Measured** on one machine |
| Certificate authenticity, validity and chain verification | **No claim** |

## Features

- ASCII case-insensitive matching with one optional whole-label wildcard at the left edge.
- Distinct results for malformed inputs and ordinary mismatches.
- A search over multiple entries that ignores malformed DNS names and stops on a match.
- No heap allocation in the matcher. The caller owns the names and list.

## Quickstart

Use x86-64 Linux with AVX2, GCC, Python 3, Rust and [Bazelisk](https://bazel.build/install/bazelisk) as `bazel`.
The [Rattle build instructions](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md#building-from-source)
cover the one-time compiler setup. If Rattle is already built at the pinned commit, start at the second clone.
The last two commands use Cargo to produce expected answers and Bazel to check them.

```bash
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

git clone https://github.com/jiayaoqijia/rustls-webpki-rattle.git
cd rustls-webpki-rattle
bazel build //...
bazel run //example
mkdir -p tests/vectors
cargo run --release --manifest-path tests/oracle/Cargo.toml > tests/vectors/names.txt
bazel run //tests/vector_test -- "$PWD/tests/vectors/names.txt"
```

The example confirms the exact and wildcard matches and the two-label rejection. The comparison prints
`vector_test: 18996 passed, 0 failed`.

For a separate project, add the `rustls_webpki_rattle` Bazel module and a local path override pointing to this
checkout. Use `@rustls_webpki_rattle//webpki` as a dependency. Keep Rattle pinned as in [MODULE.bazel](MODULE.bazel).

## Formal verification

[The specification](webpki/specs/Lib.antt) covers the ASCII DNS-ID subset of
[RFC 9525 §§6.2–6.3](https://www.rfc-editor.org/rfc/rfc9525.html#section-6.3). The input corresponds to
[dNSName in RFC 5280 §4.2.1.6](https://www.rfc-editor.org/rfc/rfc5280.html#section-4.2.1.6).
[RFC 6125 §6.4](https://www.rfc-editor.org/rfc/rfc6125.html#section-6.4) described the earlier policy.
The successor requires a wildcard to occupy a complete label. The length limits and the extra restriction on
wildcard suffixes follow the [crate's DNS rules](https://github.com/rustls/webpki/blob/7d4f8d83cc13d3f4169ef774aebb6319a376e000/src/subject_name/dns_name.rs).

```mermaid
flowchart LR
    code["Rattle functions and contracts"] --> goals["Proof obligations"]
    spec["AnTT DNS predicates"] --> goals
    goals --> checker{"AnTT"}
    answers["Loop invariants and proofs"] --> checker
    checker -->|All closed| pass["Verified build"]
    checker -->|Open goal| fail["Build fails"]
    style pass fill:#d3f9d8,stroke:#2b8a3e,color:#16213a
    style fail fill:#ffe3e3,stroke:#c92a2a,color:#16213a
```

### What is proved

The [pair contract](webpki/src/lib.rt) has three equivalences. They apply to arbitrary byte slices and both values
of the underscore flag. Invalid bytes and empty inputs are part of the contract.

| Return value | Necessary and sufficient condition |
|:--|:--|
| `Ok(true)` | Both names are valid and the selected parts are equal ignoring ASCII case |
| `Ok(false)` | Both names are valid and the selected parts differ |
| `Err(MalformedDnsIdentifier)` | At least one name is invalid |

The `Any` predicate is false on an empty list. On a nonempty list it is the disjunction of a match for the head
and a match somewhere in the tail. The [loop invariant](webpki/proofs/Invariants.antt) proves that skipping
a malformed or nonmatching entry leaves this proposition unchanged. [The example proof](example/proofs/Lib.antt)
specializes the result to two entries.

### What the proofs rest on

Human review must check that the formal model describes the intended profile. The trust boundary includes the
Rattle front end and semantics, standard library, AnTT checker, toolchain, build system, caches and machine.
Resource exhaustion and incorrect input extraction lie outside the guarantee. See [SOUNDNESS.md](SOUNDNESS.md).

### What it took

The library has 102 lines of Rattle code, 35 of contracts, 61 of definitions and 67 of proofs, excluding comments
and blank lines. It adds no axioms, proof exemptions or unsafe code.

## Design

```mermaid
flowchart TD
    expected["Client reference DNS bytes"] --> validation["Check reference grammar"]
    names["List of extracted DNS names"] --> next{"Another entry?"}
    validation --> next
    next -->|No| reject["No match"]
    next -->|Yes| form{"Both names valid?"}
    form -->|No| next
    form -->|Yes| wild{"Leftmost wildcard?"}
    wild -->|No| full["Compare complete names"]
    wild -->|Yes| suffix["Compare suffixes after one label"]
    full --> equal{"ASCII case-insensitive equality?"}
    suffix --> equal
    equal -->|Yes| accept["Match"]
    equal -->|No| next
    style accept fill:#d3f9d8,stroke:#2b8a3e,color:#16213a
    style reject fill:#ffe3e3,stroke:#c92a2a,color:#16213a
```

Each raw identifier is at most 253 bytes, counting a final reference dot. Labels contain 1 to 63 ASCII bytes.
They permit letters, digits and interior hyphens. The final label must contain a nondigit.
Set `allow_underscores` to `false` for this letters, digits and hyphens (LDH) profile. Setting it to `true`
adds the crate's underscore extension. The same profile applies to both identifiers.

A presented wildcard is exactly `*.` followed by at least two ordinary labels. It consumes exactly one reference
label. Partial wildcards, wildcard references and terminal dots on presented names are malformed.

## API

| Function | Result |
|:--|:--|
| `presented_id_matches_reference_id(shown, expected, allow_underscores)` | `Result<bool, MalformedDnsIdentifier>` |
| `verify_dns_names(expected, names, allow_underscores)` | `bool` |

A single name is `&[u8]`, a list is `&[&[u8]]` and the flag is a `bool`. Note the argument order.
The list operation has no separate error channel. An invalid reference can never match. The port exposes both
operations directly. The Rust crate normally takes a parsed certificate and a typed reference.

## What is missing

No DER or X.509 parsing, path building, signature checking, time checks, revocation or name constraints.
No IP, URI, SRV-ID or common-name fallback. Internationalized names require separate IDNA processing before the
call. Encoded A-labels are compared as bytes. The matcher does not validate Punycode or check public suffixes.

For related work, [rattle-x509](https://github.com/safdafang/rattle-x509/tree/14e374506256a3fc71c729865f4933365e8e4b56)
includes DER, X.509 and DNS wildcard matching. [rattle-tls](https://github.com/mikekelly/rattle-tls/tree/f4ff74543cb2b9d013ca483e7f10a7b42210f4a4)
implements a TLS profile. This matcher is independent of both.

## Use it with an AI model

The [skill](skills/rustls-webpki-rattle/SKILL.md) describes the profile flag, input order and contract use.
The [plugin metadata](.claude-plugin) points here.

## Layout

| Path | Purpose |
|:--|:--|
| [webpki/src](webpki/src) | Total matcher and contracts |
| [webpki/specs](webpki/specs) | Grammar, suffixes, pair and list predicates |
| [webpki/proofs](webpki/proofs) | Invariants and proof obligations |
| [example](example) | Checked two-entry wrapper with runtime examples |
| [tests](tests) | Rust oracle and Rattle vector reader |
| [bench](bench) | Both timing drivers |

## Tests

The [oracle](tests/oracle) pins rustls-webpki 0.103.17 and rustls-pki-types 1.16.0. A synthetic DER envelope
exposes the supplied dNSName values to `EndEntityCert::verify_is_valid_for_subject_name`. The fixture contains
placeholder fields and no usable signature. An invalid typed reference counts as a rejection.

For each pair the Rust driver checks the candidate alone and between two malformed names. The two answers agree.
There are 2,098 positive and 16,890 negative pairs. The corpus includes every byte value at every position of
`ab-c.xy.test`, labels around 63 bytes, full names around 253 bytes, root dots, case changes and wildcard depth.
The [reader](tests/vector_test) checks both APIs in both profiles. For LDH it additionally rules out underscores
in either input. Eight direct checks include error classification and the empty list.

### Planted bugs

On the initial implementation, ten separate edits each broke the build. Nine had a clean failure in a contract
or value proof. They changed the digit range, the last uppercase letter, the maximum label width, the numeric
last-label rule, the wildcard character, the terminal dot, the raw name length, the pair answer and the search
result. The tenth changed the separator in the suffix scan. Its failure also involved a renamed proof obligation,
so it is excluded from the count.

After moving reference validation outside the list loop, two further edits tested the revised implementation.
Keeping the wrong half of a split broke both suffix proofs and the termination argument. Reversing the cached
validity flag broke the pair result contracts. In total, 11 of 12 edits gave counted proof failures.

## Benchmarks

Nanoseconds per lookup of four names, best of nine batches of 30,000 queries on x86-64 Linux, Intel Xeon
2.20 GHz. First and third refer to exact matching positions. The wildcard is last. The last row is an unmatched
two-label prefix. Each query includes validation of the reference bytes.

These measurements cover different public interfaces. Rattle reads extracted byte slices. Rust visits the
subjectAltName field of a parsed certificate. Construction and parsing of the outer test certificate are outside
the timed region. Rattle uses O3 and assumes AVX2. Rust 1.97.1 uses release mode with LTO and one code generation
unit. Results vary with machine load.

| Query | Rattle | Rust | Rust + AVX2 |
|:--|--:|--:|--:|
| First | 200.74 | 442.08 | 436.63 |
| Third | 369.96 | 789.61 | 909.38 |
| Wildcard | 606.39 | 1,274.47 | 1,455.54 |
| Miss | 992.06 | 1,352.97 | 1,318.59 |

Rattle used less time on these four queries in this run. The work differs between APIs and timings varied
substantially between runs on the shared host. These figures do not isolate the cost of wildcard comparison.

```bash
bazel run //bench
cargo run --release --manifest-path bench/rust/Cargo.toml
RUSTFLAGS="-C target-feature=+avx2" cargo run --release --manifest-path bench/rust/Cargo.toml
```

## FAQ

**Does `*.example.test` cover `example.test`?** No. The wildcard must consume one label.
It also cannot cover `a.b.example.test`.

**Can I pass a Unicode hostname?** Perform IDNA processing first. Raw non-ASCII bytes are invalid here.

**Why can a malformed entry appear before a successful one?** The list operation looks for any valid matching
DNS name. Decoding the certificate and handling structural errors are separate responsibilities of the caller.

## Security

Read [SECURITY.md](SECURITY.md) for private reporting. The
[RustSec advisories for rustls-webpki](https://rustsec.org/packages/rustls-webpki.html) concerning path building,
intermediate trust, revocation lists and URI or wildcard name constraints cover operations outside this component.
The proofs do not establish protection against those issues. Name constraints concern what a certificate
authority may issue, a separate question from whether a DNS entry matches the reference.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for tests, proof checks and reporting expectations.

## License and credits

[GPL-3.0-only](LICENSE). The rustls-webpki contributors provide the comparison implementation.
See [THIRD_PARTY.md](THIRD_PARTY.md) for the ISC terms and credits.
