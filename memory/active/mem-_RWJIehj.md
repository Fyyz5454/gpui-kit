---
id: mem-_RWJIehj
title: Controlled value değişince bileşen içi etkileşim durumunu sıfırla; bayat istek unpin'de yüzeye çıkar
tags:
  - ui-components
  - controlled-value
  - testing
author: Fyyz5454
source: memory_propose
proposed_at: 2026-12-01T23:20:07.985Z
---
Kural: Bir bileşen hem kontrollü prop (ör. HiddenSidesPane::pinned_side gibi caller-owned değer) hem de kendi iç etkileşim durumu (ör. hover/fare isteği) tutuyorsa, kontrollü değer her değiştiğinde iç etkileşim durumunu da geçersiz kıl. Aksi halde kontrollü mod suspend ettiği input akışını dondurur ve kontrol geri bırakıldığında (unpin) bayat istek yeniden yüzeye çıkar: taraf kapatılması gerekirken açık kalır.

Kanıt (tek satır örnek): crates/component/src/hidden_sides_pane.rs — pin sırasında fare kuralı atlanınca runtime.shown=Some(Left) dondu; unpin sonrası node kapanmadı; davranış testi yakaladı, düzeltme pin değişiminde shown=None.

Test dersi: Böyle bileşenlerde davranış testi tüm döngüyü kapsamalı (hover → pin → unpin); sadece hover'ı test edersen bu sınıf hata sessiz kalır.
