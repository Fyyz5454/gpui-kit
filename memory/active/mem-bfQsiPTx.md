---
id: mem-bfQsiPTx
title: gpui Entity::update otomatik notify etmez; RenderOnce render'ı view lease'i dışında
tags:
  - gpui
  - gotcha
  - performans
author: Fyyz5454
source: memory_propose
proposed_at: 2026-11-30T21:55:52.168Z
---
İki kanıtlanmış gpui (0.2.2) davranışı: (1) `Entity::update` observer'ları kendiliğinden serbest bırakmaz — observe/notify zinciri yalnız `cx.notify()` çağrılınca effect olarak işlenir (kanıt: registry gpui-0.2.2/src/app.rs:2034-2043, app.rs:2148 update_entity, entity_map.rs:126 end_lease). Yani keyed-state `update(cx, …)` kapanışında koşullu `cx.notify()` varsa yüksek sıklıklı event'ler (mouse-move) gereksiz repaint üretmez — "her update render tetikler" varsayımı YANLIŞ. (2) `#[derive(IntoElement)]` RenderOnce bileşenlerinin `render()`'ı window paint fazında, view'in render lease'i DIŞINDA çalışır; view lease yalnız view'in kendi `Render::render` kapanışını sarar (view.rs:47; lease zaten alınmışsa double_lease_panic: entity_map.rs:110-117). Dolayısıyla render-time callback'ten (ör. render sırasında ateşlenen on_pinned_change) aynı view'e `view.update` geçerlidir, panic olmaz. Örnek olay: hidden_sides_pane render + story view.update (REVIEW-HS.md, 01.12.2026).
