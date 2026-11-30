---
id: mem-Iax8UQwR
title: "Popup closure'larında App yok: ActiveTheme yalnız App'te — closure'a &Theme geçir"
tags:
  - gpui
  - theme
  - active-theme
  - hover-card
  - gotcha
author: Fyyz5454
source: memory_propose
proposed_at: 2026-11-30T20:53:54.164Z
---
gpui-kit / gpui-pre 0.3.15'te popup/içerik closure'larında `&mut App` yoktur: `ActiveTheme` yalnız `App` için impl edilir (kanıt: crates/component/src/theme/mod.rs:48; gpui `AppContext` trait'inde `global()` da yok — kanıt: gpui-pre src/gpui.rs:174), bu yüzden `HoverCard::content` gibi `Fn(..., &mut Context<HoverCardState>)` imzalı closure'lardan tema OKUNAMAZ. Kanıtlanmış çözüm (30.11.2026, T-11): callback'e `&Theme` geçir — `Theme: Clone` (kanıt: theme/mod.rs:160 `#[derive(Debug, Clone, ...)]`), bileşen render'ında (`cx: &mut App`) bir kez clone edip `Arc<Theme>` ile paylaştır (bkz: crates/component/src/browser_tabs.rs `wrap_preview` + `preview_content`). Gelecek oturum aynı sarmalama sorununda spike yapmasın: imza `Fn(&T, &Theme) -> AnyElement`.
