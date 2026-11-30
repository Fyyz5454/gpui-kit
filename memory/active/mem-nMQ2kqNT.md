---
id: mem-nMQ2kqNT
title: "story-web wasm doğrulaması nightly ister: kökten stable çalıştırma E0554 tuzağı"
tags:
  - wasm
  - story-web
  - toolchain
  - verification
  - gotcha
author: Fyyz5454
source: memory_propose
proposed_at: 2026-11-30T20:11:45.688Z
---
gpui-kit'te story-web wasm doğrulaması yaparken: cargo'ydu repo KÖKÜNDEN çalıştırılırsa aktif toolchain stable olur ve `cargo check -p gpui-component-story-web --target wasm32-unknown-unknown` dış bağımlılıkta `wasm_thread 0.3.3` E0554 hatasıyla düşer (`#![feature(stdarch_wasm_atomic_wait)]`) — bu bir KOD hatası değil, toolchain seçim tuzağıdır (wasm_thread, gpui-pre-scheduler'ın `wasm-threads` feature'ı üzerinden gelir; gpui-kit'in DEFAULT `web-threads` özelliği açar; kanıt: `cargo tree -e features -i wasm_thread`).

Doğru yöntem: repo `crates/story-web/rust-toolchain.toml` ile kanal sabitler (30.11.2026 itibarıyla `nightly-2026-10-31`; tarih güncellenebilir — dosyaya bak); bu dosya yalnız cargo o DİZİNDEN çalışınca uygulanır. Ya `crates/story-web` dizininden çalıştır ya da `cargo +<o kanal> check ...`. Kanıt: CI aynı nightly'yi kurup story-web dizininden derler (bkz: .github/workflows/release-website.yml:56-59, :76-79; yerel teyit 30.11.2026: `cargo +nightly-2026-10-31 check -p gpui-component-story-web --target wasm32-unknown-unknown` → Finished, hata 0; stable kökten → E0554).
