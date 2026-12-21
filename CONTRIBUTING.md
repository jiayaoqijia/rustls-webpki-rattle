# Contributing

Use the [quickstart](README.md#quickstart) on x86-64 Linux. Report vulnerabilities privately following
[SECURITY.md](SECURITY.md). Use only synthetic test inputs.

1. Compare the relevant definitions with RFC 9525 and the pinned Rust API. Include a regression test for each bug.
2. Preserve the contracts, including the caller domain, rejection behavior and termination. Keep the library free
   of unsafe code, added axioms and proof exemptions.
3. Iterate with `bazel run //webpki:webpki.dev`. Require exit status zero from `bazel build //...` for a verdict.
4. Run the example and the vector comparison. Run both benchmark drivers when changing performance.
5. Include commands, results, CPU and compiler revisions in the pull request. Mention any omitted checks.
   There is no CI.

Contributions are licensed under [GPL-3.0-only](LICENSE). Add copyright and SPDX lines to new sources.
Credit external material in [THIRD_PARTY.md](THIRD_PARTY.md) and include the required licenses.
