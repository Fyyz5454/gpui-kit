---
id: mem-lQrS3cqS
title: "GSDproject: oh-my-opencode sistem özellikleriyle 1:1 parite zorunlu (model katmanı hariç)"
tags:
  - gsd
  - gsdproject
  - architecture
  - migration
  - feedback
author: Fyyz5454
source: memory_propose
proposed_at: 2026-12-01T06:24:45.991Z
---
KURAL (kullanıcı kararı, 01.12.2026): ~/.config/opencode/agent/ altındaki GSDproject sistemi (amir + subagent modları), oh-my-opencode plugin'inin (code-yeongyu/oh-my-opencode; opensoft fork) agent modlarının ÖZELLİKLERİNİ ve ÇALIŞMA SİSTEMİNİ 1:1 yansıtmak zorundadır.

Model katmanı hariç tutulur: OMO'nun çoklu model kadrosu (Sisyphus=Opus, Oracle=GPT, FrontendIE=Gemini, Librarian=Sonnet, Explore=Grok) EL EDİLİR; tüm GSD modları bulut GLM (zai/glm-5.3-flash) ile çalışır. Sadece sistem/özellik/davranış katmanı alınır.

Kapsam (OMO → GSD hedef eşlemesi): Sisyphus amir + delegate_task arka plan subagent devri → GSDproject amir; Atlas kategori bazlı yönlendirme → oto yönlendirme; Oracle (tasarım/zor debug danışmanı) → yeni mod; Librarian (resmî docs + açık kaynak kod arama) → gsd-researcher yeti genişletme; Explore hızlı keşif → yerleşik explore + keşif akışı; Frontend UI/UX → yeni mod; Metis plan danışmanı → plan kapısı; Momus eleştirmen → gsd-reviewer güçlendirme; Multimodal Looker → yeni mod; Sisyphus Junior → arka plan yardımcı; Todo Continuation Enforcer + Comment Checker + context injection hook'ları → davranış sözleşmesi kuralları; ultrawork/ulw tek anahtar kelime → tek giriş noktası eşdeğeri.

Kaynak kanıt: src/agents/index.ts, sisyphus.ts, atlas.ts (@opensoft dev branch, 01.12.2026).
