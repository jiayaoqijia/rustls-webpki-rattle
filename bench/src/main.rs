// Copyright 2026 The rustls-webpki-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

mod times;

fn measure(label: &str, expected: &[u8], names: &[&[u8]]) {
    use std::hint::black_box;
    use std::time::Instant;

    let mut best = u64::MAX;
    let mut hits = 0u64;
    for _ in 0..9 {
        let start = Instant::now();
        for _ in 0..times::COUNT {
            if webpki::verify_dns_names(black_box(expected), black_box(names), true) {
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
