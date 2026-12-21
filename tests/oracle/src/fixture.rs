// Copyright 2026 The rustls-webpki-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

// Synthetic envelope for the public EndEntityCert API. No usable key or signature.
// Keep this setup out of the timed region of the Rust benchmark.
fn wrap(tag: u8, payload: &[u8]) -> Vec<u8> {
    let n = payload.len();
    let mut value = vec![tag];
    if n < 128 {
        value.push(n as u8);
    } else if n < 256 {
        value.extend_from_slice(&[0x81, n as u8]);
    } else {
        assert!(n < 65536);
        value.extend_from_slice(&[0x82, (n >> 8) as u8, n as u8]);
    }
    value.extend_from_slice(payload);
    value
}

pub fn certificate(names: &[&[u8]]) -> Vec<u8> {
    let mut sans = Vec::new();
    for name in names {
        sans.extend(wrap(0x82, name));
    }
    let mut extension = vec![0x06, 3, 0x55, 0x1d, 0x11];
    extension.extend(wrap(4, &wrap(0x30, &sans)));
    let algorithm = [0x30, 5, 0x06, 3, 0x2b, 0x65, 0x70];
    let mut tbs = vec![0xa0, 3, 2, 1, 2, 2, 1, 1];
    tbs.extend(algorithm);
    for _ in 0..4 {
        tbs.extend([0x30, 0]); // Empty issuer, validity, subject and key placeholders.
    }
    tbs.extend(wrap(0xa3, &wrap(0x30, &wrap(0x30, &extension))));
    let mut cert = wrap(0x30, &tbs);
    cert.extend(algorithm);
    cert.extend([3, 2, 0, 0]);
    wrap(0x30, &cert)
}
