// Copyright 2026 The rustls-webpki-rattle Authors
// Copyright 2026 The argon2-rattle Authors
// Copyright 2026 The murmur3-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use webpki::{presented_id_matches_reference_id, verify_dns_names};

fn field(data: &[u8], from: usize) -> (Vec<u8>, usize) {
    let (n, mut pos) = number(data, from);
    let mut bytes = Vec::new();
    for _ in 0..n {
        let (value, next) = number(data, pos);
        bytes.push(value as u8);
        pos = next;
    }
    (bytes, pos)
}

// The number at `from`, and where the next one starts.
fn number(data: &[u8], from: usize) -> (u64, usize) {
    let mut i = from;
    let mut value: u64 = 0;
    while i < data.len() && data[i] != b' ' && data[i] != b'\n' {
        value = value * 10 + (data[i] - b'0') as u64;
        i += 1;
    }
    (value, i + 1)
}

fn main() {
    let mut passed = 0;
    let mut failed = 0;
    let path = match std::env::args().nth(1) {
        Some(path) => path,
        None => {
            println!("name the file that tests/oracle wrote");
            std::process::exit(2);
        }
    };
    let data = match std::fs::read(&path) {
        Ok(data) => data,
        Err(_) => {
            println!("cannot read {}", path);
            std::process::exit(2);
        }
    };
    let mut from = 0;
    while from < data.len() {
        let (want, next) = number(&data, from);
        let (shown, next) = field(&data, next);
        let (expected, next) = field(&data, next);
        let matches = want != 0;
        let allowed = matches && !shown.contains(&b'_') && !expected.contains(&b'_');
        let pair = presented_id_matches_reference_id(&shown, &expected, true);
        let strict = presented_id_matches_reference_id(&shown, &expected, false);
        let names: [&[u8]; 3] = [b"*", &shown, b"bad..name"];
        if (pair == Ok(true)) != matches
            || (strict == Ok(true)) != allowed
            || verify_dns_names(&expected, &names, true) != matches
            || verify_dns_names(&expected, &names, false) != allowed
        {
            failed += 1;
            if failed <= 5 {
                println!("mismatch at byte {} with expected value {}", from, want);
            }
        } else {
            passed += 1;
        }
        from = next;
    }
    assert!(!verify_dns_names(b"host.example", &[], true));
    assert!(presented_id_matches_reference_id(b"*.example", b"x.example", true).is_err());
    assert!(presented_id_matches_reference_id(b"foo.example.", b"foo.example", true).is_err());
    assert!(presented_id_matches_reference_id(b"foo.example", b"foo.example.", true) == Ok(true));
    assert!(presented_id_matches_reference_id(b"*.ab.test", b"x.y.ab.test", true) == Ok(false));
    assert!(presented_id_matches_reference_id(b"*.ab.test", b"ab.test", true) == Ok(false));
    assert!(presented_id_matches_reference_id(b"www.ab.test", b"*.ab.test", true).is_err());
    assert!(presented_id_matches_reference_id(b"_host.example", b"_host.example", false).is_err());
    println!("vector_test: {} passed, {} failed", passed + 8, failed);
    if failed != 0 || passed != 18988 {
        std::process::exit(1);
    }
}
