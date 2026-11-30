---
id: mem-Tk5nM52N
title: "GPUI offscreen render→image yalnız test-support'ta: tab_preview hover_card fallback zorunlu"
tags:
  - gpui
  - spike
  - tab_preview
  - offscreen-render
  - gotcha
author: Fyyz5454
source: memory_propose
proposed_at: 2026-11-30T20:33:59.058Z
---
gpui-kit'te (gpui-pre 0.3.15) sekmelerde hover'da GERÇEK thumbnail için offscreen render→image kabiliyeti ÜRETİMDE YOK: `Window::render_to_image() -> anyhow::Result<image::RgbaImage>` mevcut ama `#[cfg(any(test, feature = "test-support"))]` altında (kanıt: gpui-pre src/window.rs:3265-3269; kullanım örneği src/app/headless_app_context.rs:177-179). Test-support feature'ını tüketiciye zorlamak bir bileşen için uygun değil. Sonuç (30.11.2026 T-10 spike kararı): sekme önizlemesi hover_card tabanlı kartla çözülür (`tab_preview(bool)` builder; kanıt tab_bar.rs/browser_tabs.rs); gerçek thumbnail DOĞRULANMADI olarak raporlanır. Gelecek oturum bunun için spike'ı yeniden yapmasın; GPUI üretim API'si gelirse yeniden değerlendir.
