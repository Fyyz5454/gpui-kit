---
id: mem-ISLv586L
title: GPUI on_click + track_focus Enter/Space'te ClickEvent::Keyboard üretir (bağlama gerek yok)
tags:
  - gpui
  - a11y
author: Fyyz5454
source: memory_propose
proposed_at: 2026-12-01T23:25:12.393Z
---
gpui-pre 0.3.x'te stateful (.id()) + track_focus'lu bir elementte on_click, klavye aktivasyonunu da alır: odaklıyken Enter ve Space, ClickEvent::Keyboard varyantıyla aynı handler'a düşer; ayrı key_context/binding gerekmez. Proje kanıtı: crates/component/src/button/button.rs:1561 testi ["enter","space"] ikisini de aynı on_click yoluyla döngüler, :1538'te ClickEvent::Keyboard ayrımı yapılır. Bileşene a11y klavye yolu eklerken (ör. grip'ler, hidden_sides_pane.rs:323) ayrı on_key_down yazma; yalnız track_focus + tab_stop + on_click yeter. "Space" için bileşen-düzeyi test yazılacaksa testte ikisini de bas.
