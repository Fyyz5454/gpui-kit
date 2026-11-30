---
id: mem-ZNvWrVRw
title: "gpui on_mouse_up yalnız hover'da gelir: pane dışı bırakma için on_mouse_up_out şart"
tags:
  - gpui
  - gotcha
  - mouse
author: Fyyz5454
source: memory_propose
proposed_at: 2026-11-30T21:55:52.037Z
---
gpui (0.2.2) `Interactivity::on_mouse_up` listener'ı yalnızca `hitbox.is_hovered(window)` iken tetiklenir (kanıt: registry gpui-0.2.2/src/elements/div.rs:180-181). Eleman ÜZERİNDE basılıp DIŞARIDA bırakılan tık elemana ulaşmaz; yalnız on_mouse_up kullanan bir bileşende "pressed" bayrağı takılı kalır ve sonraki tam tıklamaya kadar etkileşim ölür. JavaFX/ControlsFX'ten gelen tek bir on_mouse_up deseni burada yetmez — press-grab yok. Çözüm: `.on_mouse_up_out(button, …)` (div.rs:243, capture fazında `!hitbox.is_hovered`) ile bayrağı bırak + pozisyonu yeniden değerlendir. Örnek olay: feature/hidden-sides-pane HiddenSidesPane K-5 dış-bırakma kolu (REVIEW-HS.md MAJOR-2, 01.12.2026).
