---
id: mem-4zGhZ-yB
title: "gpui-kit widget taşıma kuralı: guide'lar önce, kaynağa saygı, 1:1 sadakat"
tags:
  - feedback
  - porting
  - third-party
author: unknown
source: memory_propose
proposed_at: 2026-11-30T18:36:00.095Z
---
gpui-kit'e 3. taraf widget taşırken (kullanıcı 30.11.2026'da "ZORUNLU" diye mühürledi): (1) gpui-kit'in kendi kuralları her şeyden önce gelir — AGENTS.md + website/docs Design Guides + Coding Guides; (2) kaynak projeye tam saygı — lisans (ör. Apache-2.0/MIT), davranış listesi birebir alınır, kaynak kodu kopyalanmaz; (3) hedef 1:1 sadakat: davranış + API yüzeyi + görsel dil kaynakla aynı tutulur; çerçeve farkının (ör. egui immediate-mode → GPUI entity) zorunlu kıldığı sapmalarda guide'lar kazanır ve sapma plana açıkça yazılır. İlk örnek: egui-elegance BrowserTabs + TabBar taşıması.
