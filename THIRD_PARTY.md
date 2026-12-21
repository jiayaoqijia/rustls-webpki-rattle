# Third-party sources

New sources are licensed under [GPL-3.0-only](LICENSE). Existing works retain their terms and notices.

## DNS identity and comparison policy

The original Rattle code and AnTT definitions describe the ASCII DNS comparison in
[RFC 9525 §6](https://www.rfc-editor.org/rfc/rfc9525.html#section-6) with the dNSName representation of
[RFC 5280 §4.2.1.6](https://www.rfc-editor.org/rfc/rfc5280.html#section-4.2.1.6).
[RFC 6125](https://www.rfc-editor.org/rfc/rfc6125.html) is the earlier specification.

The function names and compatibility rules follow
[rustls-webpki 0.103.17](https://github.com/rustls/webpki/blob/7d4f8d83cc13d3f4169ef774aebb6319a376e000/src/subject_name/dns_name.rs).
Copyright 2015 Brian Smith. See its [ISC-style license](licenses/rustls-webpki/LICENSE).
Cargo downloads this crate and [rustls-pki-types 1.16.0](https://crates.io/crates/rustls-pki-types/1.16.0)
for the Rust comparison programs. Neither dependency is vendored. The synthetic fixtures were written for this
project. The tests do not include external certificates or copies of Chromium's test data.

## Rattle project templates

Build and documentation templates and the decimal vector reader adapt
[argon2-rattle](https://github.com/jiayaoqijia/argon2-rattle/tree/9b93cac8be0a0bc78bb30e6f7eec445f755ecd73)
and [murmur3-rattle](https://github.com/jiayaoqijia/murmur3-rattle/tree/e14dcb47f90362b73c47068a9945a3ad1f169361),
GPL-3.0-only. Their copyright lines are retained in the reader.

[Rattle and AnTT](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56)
are separate Apache-2.0 dependencies. Binaries include parts of the Rattle standard library.
