# Security

This is unaudited research. Do not deploy it in production. Only the current revision on `main` receives fixes.

A successful match concerns DNS bytes alone. It gives no assurance about the certificate, its issuer, path,
signature, time validity, permitted names, revocation or key usage. This function assumes the calling code has
chosen a trustworthy reference name, performed any necessary IDNA processing and correctly decoded the DNS
entries. It cannot distinguish an omitted entry from an absent one. See [SOUNDNESS.md](SOUNDNESS.md).

Use [private vulnerability reporting](https://github.com/jiayaoqijia/rustls-webpki-rattle/security/advisories/new)
for a discrepancy with the documented rules, a panic or invalid access in a total function, or a contract or
proof problem. Provide the revision, Rattle version, profile and minimal synthetic example. Avoid private names,
keys and real certificate data. See [Rattle's reporting page](https://github.com/anthropics/rattle/security)
for Rattle and AnTT issues.
