use bae_gpui_bae_kit::bridge_words::DisplayError;
use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    BridgeBootstrapStatus, BridgePendingRecord,
};
use bae_gpui_bae_kit_services::{LibraryBootstrap, LibraryBootstrapHost};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_bae_kit_views::{
    control::Control, error_details_alert, shot_elements::shot_text, ButtonAction, GpuiButton,
    GpuiSpinner, Presentations,
};
use gpui::{
    div, AnyElement, App, Context, Entity, IntoElement, ParentElement, Render, SharedString,
    Styled, Subscription, Window,
};

use crate::failure_notice::focus_of;

/// Where a restore or a join stands while it counts no step, and what it waits on.
pub(crate) struct GpuiWelcomeBootstrapStatus<H: LibraryBootstrapHost> {
    bootstrap: Entity<LibraryBootstrap<H>>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    stack: Entity<Presentations>,
    _subscriptions: [Subscription; 3],
}

impl<H: LibraryBootstrapHost> GpuiWelcomeBootstrapStatus<H> {
    pub(crate) fn new(
        bootstrap: Entity<LibraryBootstrap<H>>,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        stack: Entity<Presentations>,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = [
            cx.observe(&bootstrap, |_, _, cx| cx.notify()),
            cx.observe(&theme, |_, _, cx| cx.notify()),
            cx.observe(&strings, |_, _, cx| cx.notify()),
        ];
        Self { bootstrap, theme, strings, stack, _subscriptions: subscriptions }
    }

    /// One record the call waits on: what it is about over why, with Details.
    fn record(
        &self,
        index: usize,
        record: &BridgePendingRecord,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let subject: SharedString = strings.message(&record.subject).into();
        let reason: SharedString = strings
            .message(&bae_gpui_bae_kit::BridgeMessage {
                key: record.reason.key.clone(),
                args: Vec::new(),
            })
            .into();
        let details_label = text!(strings, Localizable, "Details").into_owned();
        let details = record.reason.detail.clone().map(|detail| {
            let shown = DisplayError {
                line: reason.to_string(),
                detail: Some(detail),
                offers_retry: false,
                is_bug: false,
            };
            let focus = focus_of(("welcome-pending-details", index), window, cx);
            let (stack, strings, title) =
                (self.stack.clone(), self.strings.clone(), subject.clone());
            let advice = reason.clone();
            GpuiButton::default().element(
                Control::new(("welcome-pending-details", index), details_label, &focus),
                theme,
                ButtonAction::Press,
                move |window, cx| {
                    let ask = error_details_alert(
                        &shown,
                        title.clone(),
                        Some(advice.clone()),
                        strings.read(cx),
                    );
                    if let Some(ask) = ask {
                        stack.update(cx, |stack, cx| stack.open_alert(ask, window, cx));
                    }
                },
                cx,
            )
        });
        div()
            .w_full()
            .flex()
            .items_center()
            .gap(ThemeSpace::GROUP)
            .child(
                div()
                    .flex_1()
                    .flex()
                    .flex_col()
                    .gap(ThemeSpace::LINE)
                    .child(shot_text(subject, cx))
                    .child(
                        GpuiThemeTextStyle::DETAIL
                            .styled_div(true)
                            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                            .child(shot_text(reason, cx)),
                    ),
            )
            .children(details)
            .into_any_element()
    }
}

impl<H: LibraryBootstrapHost> Render for GpuiWelcomeBootstrapStatus<H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let status = self.bootstrap.read(cx).status().cloned();
        let spinner = |label: String| GpuiSpinner::new(label, theme).into_any_element();
        match status {
            None | Some(BridgeBootstrapStatus::WaitingForApproval { .. }) => {
                div().into_any_element()
            }
            // The step's own line takes over as soon as it shows.
            Some(BridgeBootstrapStatus::Opening | BridgeBootstrapStatus::Loading) => {
                GpuiSpinner::unnamed(strings, theme).into_any_element()
            }
            Some(BridgeBootstrapStatus::Connecting) => {
                spinner(text!(strings, Localizable, "Connecting…").into_owned())
            }
            Some(BridgeBootstrapStatus::Registering) => {
                spinner(text!(strings, Localizable, "Registering this device…").into_owned())
            }
            Some(BridgeBootstrapStatus::Committing) => {
                spinner(text!(strings, Localizable, "Finishing…").into_owned())
            }
            Some(BridgeBootstrapStatus::Pending { records }) => {
                let waiting = spinner(text!(strings, Localizable, "Waiting…").into_owned());
                let rows: Vec<_> = records
                    .iter()
                    .enumerate()
                    .map(|(index, record)| self.record(index, record, window, cx))
                    .collect();
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(ThemeSpace::RELATED)
                    .child(waiting)
                    .children(rows)
                    .into_any_element()
            }
        }
    }
}
