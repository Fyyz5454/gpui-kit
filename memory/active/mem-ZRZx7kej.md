---
id: mem-ZRZx7kej
title: GPUI'de aynı Entity<View> iki mount noktası çalışır (T-11 spike kanıtı)
tags:
  - gpui
  - entity
  - pip
  - spike
  - gotcha
author: Fyyz5454
source: memory_propose
proposed_at: 2026-11-30T20:53:54.310Z
---
gpui-kit'te (gpui-pre 0.3.15, 30.11.2026 T-11 PiP spike) bir `Entity<V: Render>` aynı element ağacında İKİ yerde mount edilebiliyor: iki parent div'e `child(entity.clone())` verildiğinde derleniyor ve her iki mount noktasında AYRI origin'le çiziliyor (kanıt: geçici `#[gpui::test] spike_same_view_mounted_twice` — `mount-a`/`mount-b` debug bounds'ları dolu ve origin'ler farklı; test koşulup silindi). Picture-in-picture benzeri "aynı görünüm iki yerde" senaryoları için çalışılabilir; not: bu deneme mount+draw'ı kanıtlar, notify-yansıması ve state'li çocukların id çakışması ölçülmedi — state'li iç öğe varsa denemeden güvenme. gpui-pre sürüm yükseltmelerinde yeniden deneyerek doğrula.
