---
id: mem-6ZMXgHbc
title: Base Tab sol mousedown'u stop_propagation ile yutar; drag dinleyicisi Tab'ın kendisine konur, wrapper div'e asla
tags:
  - gpui-kit
  - drag
  - tabs
  - gotcha
author: Fyyz5454
source: memory_propose
proposed_at: 2026-12-06T15:03:07.388Z
---
gpui-base Tab (crates/base/src/tabs.rs:196-207) sol düğme mousedown'u koşulsuz cx.stop_propagation() ile yutar — bilinçli sözleşme: Div'in otomatik odak işleyicisini atlamak, Button benzeri nötr kontrol geometrisi (yorum satırında gerekçesi var). Sonuç: bir Tab'ı sürüklemek gibi pointer-başlangıçlı etkileşimler için on_drag/on_drag_move/drag_over/on_drop dinleyicileri Tab'ın kendisine eklenir (crates/component/src/tab/tab_bar.rs attach_drag_reorder, 2026-12-06 düzeltmesi); onları saran bir div'e koymak sessizce çalışmaz çünkü wrapper basıncı hiç duymaz. Bu kural Tab ile sınırlı değil: gpui-kit'te base'den gelen bir kontrolü event-başlangıçlı bir davranışa bağlamadan önce base'in mousedown/focus sözleşmesini oku; düzeltme base'i değiştirmek değil, dinleyicinin yerini seçmektir (base katmanı kullanıcı isteği olmadan değiştirilmez — AGENTS.md).
