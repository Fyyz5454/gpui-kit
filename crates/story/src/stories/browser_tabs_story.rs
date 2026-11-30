use gpui_kit::component::{
    ActiveTheme as _,
    browser_tabs::{BrowserTab, BrowserTabs, BrowserTabsEvent, BrowserTabsState},
    h_flex,
    switch::Switch,
    v_flex,
};
use gpui_kit::*;

use crate::section;

/// Interactive example of the [`BrowserTabs`] strip. The story owns the
/// state entity, subscribes to its events and answers `NewRequested` by
/// adding an "Untitled-N" tab itself — the caller decides, the strip never
/// adds tabs on its own.
pub struct BrowserTabsStory {
    tabs: Entity<BrowserTabsState>,
    untitled: usize,
    last_event: Option<SharedString>,
    drag_reorder: bool,
    tab_preview: bool,
    _subscriptions: Vec<Subscription>,
}

impl super::Story for BrowserTabsStory {
    fn title() -> &'static str {
        "Browser Tabs"
    }

    fn description() -> &'static str {
        "A browser-style closable tab strip with unsaved-changes dots and a new-tab button."
    }

    fn new_view(window: &mut Window, cx: &mut App) -> Entity<impl Render> {
        Self::view(window, cx)
    }
}

impl BrowserTabsStory {
    pub fn view(window: &mut Window, cx: &mut App) -> Entity<Self> {
        cx.new(|cx| Self::new(window, cx))
    }

    fn new(window: &mut Window, cx: &mut Context<Self>) -> Self {
        let tabs = cx.new(|cx| {
            BrowserTabsState::new(window, cx)
                .with_tab(BrowserTab::new("readme", "README.md"))
                .with_tab(BrowserTab::new("theme", "theme.rs").dirty(true))
                .with_tab(BrowserTab::new("button", "widgets/button.rs"))
        });

        let _subscriptions = vec![
            cx.subscribe(&tabs, |this, _, event: &BrowserTabsEvent, cx| match event {
                BrowserTabsEvent::NewRequested => {
                    this.untitled += 1;
                    let id = SharedString::from(format!("untitled-{}", this.untitled));
                    let label = SharedString::from(format!("Untitled-{}", this.untitled));
                    this.tabs
                        .update(cx, |tabs, _| tabs.add_tab(BrowserTab::new(id, label)));
                    this.last_event = Some("NewRequested".into());
                    cx.notify();
                }
                BrowserTabsEvent::Activated(id) => {
                    this.last_event = Some(format!("Activated {id}").into());
                    cx.notify();
                }
                BrowserTabsEvent::Closed(id) => {
                    this.last_event = Some(format!("Closed {id}").into());
                    cx.notify();
                }
            }),
        ];

        Self {
            tabs,
            untitled: 0,
            last_event: None,
            drag_reorder: false,
            tab_preview: false,
            _subscriptions,
        }
    }

    fn event_label(&self) -> SharedString {
        self.last_event
            .clone()
            .unwrap_or_else(|| "No event yet — click a tab, × or +.".into())
    }

    /// The live test row: a switch per strip capability, so the flags can be
    /// turned on and off without leaving the story.
    fn toggles(&self, cx: &Context<Self>) -> impl IntoElement {
        let drag_reorder = self.drag_reorder;
        let tab_preview = self.tab_preview;

        h_flex()
            .items_center()
            .gap_4()
            .child(
                Switch::new("drag-reorder-toggle")
                    .checked(drag_reorder)
                    .label("Drag reorder")
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.drag_reorder = *checked;
                        cx.notify();
                    })),
            )
            .child(
                Switch::new("tab-preview-toggle")
                    .checked(tab_preview)
                    .label("Tab preview")
                    .on_click(cx.listener(|this, checked: &bool, _, cx| {
                        this.tab_preview = *checked;
                        cx.notify();
                    })),
            )
    }
}

impl Render for BrowserTabsStory {
    fn render(&mut self, _: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let event_label = self.event_label();
        let toggles = self.toggles(cx);

        v_flex()
            .w_full()
            .items_center()
            .gap_6()
            .child(toggles)
            .child(
                section("Default")
                    .description(
                        "Activate, close and create tabs; the story adds an Untitled-N tab for every + click.",
                    )
                    .w(px(560.))
                    .items_center()
                    .child(
                        BrowserTabs::new("browser-tabs", &self.tabs)
                            .drag_reorder(self.drag_reorder)
                            .tab_preview(self.tab_preview),
                    )
                    .child(
                        div()
                            .mt_2()
                            .text_xs()
                            .text_color(cx.theme().muted_foreground)
                            .child(event_label),
                    ),
            )
            .child(
                section("Narrow")
                    .description(
                        "The same state without the + button, with tabs capped at 160px.",
                    )
                    .w(px(560.))
                    .items_center()
                    .child(
                        BrowserTabs::new("browser-tabs-narrow", &self.tabs)
                            .show_new_button(false)
                            .max_tab_width(px(160.))
                            .drag_reorder(self.drag_reorder)
                            .tab_preview(self.tab_preview),
                    ),
            )
    }
}
