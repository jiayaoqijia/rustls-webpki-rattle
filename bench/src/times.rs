// Copyright 2026 The rustls-webpki-rattle Authors
// SPDX-License-Identifier: GPL-3.0-only

pub const COUNT: u64 = 30000;

pub fn report(label: &str, best: u64, hits: u64) {
    let units = best * 100 / COUNT;
    println!("{} {}.{:02} ns, {} matches", label, units / 100, units % 100, hits);
}

pub fn all() {
    let names: [&[u8]; 4] = [
        b"mail.example.test", b"api.example.test", b"www.example.test", b"*.service.example.test",
    ];
    crate::measure("first", b"MAIL.example.test", &names);
    crate::measure("third", b"www.example.test.", &names);
    crate::measure("wildcard", b"app.service.example.test", &names);
    crate::measure("miss", b"a.b.service.example.test", &names);
}
