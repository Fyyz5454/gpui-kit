use gpui_kit::component::{
    ActiveTheme as _, StyledExt as _,
    browser_tabs::{BrowserTab, BrowserTabs, BrowserTabsEvent, BrowserTabsState},
    button::{Button, ButtonVariants as _},
    h_flex,
    switch::Switch,
    theme::Theme,
    v_flex,
};
use gpui_kit::prelude::FluentBuilder as _;
use gpui_kit::*;

use crate::section;

/// The real-content view for one demo tab: the hover card shows it while
/// resting on a tab and the "Selected Tab Content" panel mounts it for the
/// active tab, so the two stay the same family by construction. The
/// icon-and-label card stays as the component's own fallback for callers
/// that hand in nothing.
fn preview_for(id: &str, theme: &Theme) -> AnyElement {
    let heading = |text: &'static str| div().text_sm().font_semibold().child(text);

    match id {
        "readme" => {
            v_flex()
                .gap_2()
                .w(px(220.))
                .child(heading("README.md"))
                .child(div().text_xs().text_color(theme.muted_foreground).child(
                    "A browser-style closable tab strip with a dirty dot and a new-tab button.",
                ))
                .child(
                    div().text_xs().child(
                        "Hold a tab to drag it onto another; rest on one to read this card.",
                    ),
                )
                .into_any_element()
        }
        "theme" => v_flex()
            .gap_2()
            .w(px(190.))
            .child(heading("theme.rs"))
            .child(
                h_flex()
                    .gap_1()
                    .child(
                        div()
                            .size_6()
                            .rounded(theme.radius)
                            .bg(theme.primary)
                            .border_1()
                            .border_color(theme.border),
                    )
                    .child(
                        div()
                            .size_6()
                            .rounded(theme.radius)
                            .bg(theme.accent)
                            .border_1()
                            .border_color(theme.border),
                    )
                    .child(
                        div()
                            .size_6()
                            .rounded(theme.radius)
                            .bg(theme.secondary)
                            .border_1()
                            .border_color(theme.border),
                    )
                    .child(
                        div()
                            .size_6()
                            .rounded(theme.radius)
                            .bg(theme.border)
                            .border_1()
                            .border_color(theme.border),
                    ),
            )
            .child(
                div()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child("Colors resolve from the active theme tokens."),
            )
            .into_any_element(),
        "button" => v_flex()
            .gap_2()
            .w(px(190.))
            .child(heading("widgets/button.rs"))
            .child(Button::new("preview-button-primary").label("Primary"))
            .child(
                Button::new("preview-button-secondary")
                    .secondary()
                    .label("Secondary"),
            )
            .child(Button::new("preview-button-ghost").ghost().label("Ghost"))
            .into_any_element(),
        // Untitled-N and anything unknown: the strip may add tabs at
        // runtime, so the mapping must tolerate new ids.
        _ => v_flex()
            .gap_1()
            .w(px(160.))
            .child(heading("Untitled"))
            .child(
                div()
                    .text_xs()
                    .text_color(theme.muted_foreground)
                    .child("A brand new tab."),
            )
            .into_any_element(),
    }
}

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
        let selected = self.tabs.read(cx).selected();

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
                            .tab_preview(self.tab_preview)
                            .preview_content(|tab, theme| preview_for(tab.id(), theme)),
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
                section("Selected Tab Content")
                    .description(
                        "The panel follows the active tab and holds the same content family the hover preview card shows.",
                    )
                    .w(px(560.))
                    .items_center()
                    .child(
                        div()
                            .w_full()
                            .min_h(px(180.))
                            .p_4()
                            .rounded(cx.theme().radius)
                            .border_1()
                            .border_color(cx.theme().border)
                            .when(selected.is_none(), |panel| {
                                panel.child(
                                    div()
                                        .text_sm()
                                        .text_color(cx.theme().muted_foreground)
                                        .child(
                                            "No tab is open — use the + button to create one.",
                                        ),
                                )
                            })
                            .when_some(selected, |panel, id| {
                                panel.child(preview_for(&id, cx.theme()))
                            }),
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
                            .tab_preview(self.tab_preview)
                            .preview_content(|tab, theme| preview_for(tab.id(), theme)),
                    ),
            )
    }
}
