// Copyright 2026 The rustls-webpki-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

use rustls_pki_types::{CertificateDer, DnsName, ServerName};
use webpki::EndEntityCert;

mod times {
    include!("../../src/times.rs");
}
mod fixture {
    include!("../../../tests/oracle/src/fixture.rs");
}

fn measure(label: &str, expected: &[u8], names: &[&[u8]]) {
    use std::hint::black_box;
    use std::time::Instant;

    let bytes = fixture::certificate(names);
    let der = CertificateDer::from(bytes.as_slice());
    let cert = EndEntityCert::try_from(&der).unwrap();
    let mut best = u64::MAX;
    let mut hits = 0u64;
    for _ in 0..9 {
        let start = Instant::now();
        for _ in 0..times::COUNT {
            let name = DnsName::try_from(black_box(expected)).unwrap();
            if black_box(&cert).verify_is_valid_for_subject_name(&ServerName::DnsName(name)).is_ok() {
                hits += 1;
            }
        }
        best = best.min(start.elapsed().as_nanos() as u64);
    }
    times::report(label, best, hits);
}

fn main() {
    times::all();
}
