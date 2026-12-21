// Copyright 2026 The rustls-webpki-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod fixture;

use rustls_pki_types::{CertificateDer, DnsName, ServerName};
use webpki::EndEntityCert;
use std::io::{BufWriter, Write};

fn check(names: &[&[u8]], expected: &[u8]) -> bool {
    let Ok(name) = DnsName::try_from(expected) else { return false };
    let bytes = fixture::certificate(names);
    let der = CertificateDer::from(bytes.as_slice());
    let cert = EndEntityCert::try_from(&der).unwrap();
    cert.verify_is_valid_for_subject_name(&ServerName::DnsName(name)).is_ok()
}

fn main() {
    let mut out = BufWriter::new(std::io::stdout().lock());
    let mut line = |shown: &[u8], expected: &[u8]| {
        let single = check(&[shown], expected);
        let list = check(&[b"*", shown, b"bad..name"], expected);
        assert_eq!(single, list);
        write!(out, "{}", u8::from(single)).unwrap();
        for field in [shown, expected] {
            write!(out, " {}", field.len()).unwrap();
            for b in field {
                write!(out, " {b}").unwrap();
            }
        }
        writeln!(out).unwrap();
    };
    let mut corpus: Vec<Vec<u8>> = [
        "", ".", "..", "*", "*.", "*.test", "*.example.test", "w*.example.test", "*.*.test",
        "*a.example.test", "a.*.test", "example.test", "www.example.test", "WWW.Example.TEST.",
        "www.example.test.", "www.example.test..", "a.b.example.test", ".example.test",
        "example..test", "www..test", "a", "A.", "0", "0.", "1.2.3.4", "a.1", "1.b",
        "-host.test", "host-.test", "a-b.test", "a--b.test", "_", "_host.test", "a_b.test",
        "xn--bcher-kva.test", "bücher.test", "a\0b.test", "host:443", "a.12a", "a.999.",
    ].iter().map(|name| name.as_bytes().to_vec()).collect();
    for len in [1, 62, 63, 64] {
        corpus.push(format!("{}.example.test", "z".repeat(len)).into_bytes());
    }
    for n in 250..=255 {
        let long = "a".repeat(63);
        corpus.push(format!("{long}.{long}.{long}.{}", "z".repeat(n - 192)).into_bytes());
    }
    for shown in &corpus {
        for expected in &corpus {
            line(shown, expected);
        }
        line(shown, &shown.to_ascii_uppercase());
        let mut absolute = shown.clone();
        absolute.push(b'.');
        line(shown, &absolute);
    }
    // Every byte at each position of a simple name, on each side of the comparison.
    for i in 0..12 {
        for b in 0..=255 {
            let base = b"ab-c.xy.test";
            let mut changed = *base;
            changed[i] = b;
            line(&changed, base);
            line(base, &changed);
            line(&changed, &changed);
            line(&changed, &changed.to_ascii_uppercase());
            line(b"*.xy.test", &changed);
        }
    }
    for n in 0..=256 {
        let first = "v".repeat(n);
        let plain = format!("{first}.example.test");
        let dotted = format!("{plain}.");
        line(b"*.example.test", plain.as_bytes());
        line(b"*.example.test", dotted.as_bytes());
        line(plain.as_bytes(), dotted.as_bytes());
        line(dotted.as_bytes(), plain.as_bytes());
    }
}
