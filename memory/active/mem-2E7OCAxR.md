---
id: mem-2E7OCAxR
title: GPUI fluent drag_over is style-only; on_drag_move gives pointer position and bounds
tags:
  - gpui
  - drag-drop
  - api-gotcha
author: Fyyz5454
source: memory_propose
proposed_at: 2026-12-01T06:30:49.492Z
---
In gpui-pre (0.3.x, Zed snapshot), the fluent `InteractiveElement::drag_over::<T>(...)` only takes a STYLE refinement closure `Fn(StyleRefinement, &T, &mut Window, &mut App) -> StyleRefinement` — it has no event and no pointer position. To act on drag movement (e.g. resolve which half of a drop target the pointer is on, as TabBar's drag-to-reorder does in tab_bar.rs), use the fluent `InteractiveElement::on_drag_move::<T>(...)`: it receives a `DragMoveEvent<T>` with public `.event` (MouseMoveEvent, has `.position`) and `.bounds` (the element's hitbox bounds). Caveat: on_drag_move fires for EVERY move of an active drag, inside or outside the element (capture phase), so guard with `event.bounds.contains(&event.event.position)` before writing shared state. `on_drop::<T>` still delivers only `(&T, &mut Window, &mut App)` with no position — derive the side during moves, store it (e.g. a `use_keyed_state` Entity), and read it back at drop time.
