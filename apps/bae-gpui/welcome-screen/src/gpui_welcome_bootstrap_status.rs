use bae_gpui_bae_kit::bridge_words::{DisplayName, PendingReasonFailure};
use bae_gpui_bae_kit::{
    bridge_reset_words,
    strings::Strings,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
    BridgeBootstrapStatus, BridgePendingRecord, BridgeStoredAt,
};
use bae_gpui_bae_kit_services::{LibraryBootstrap, LibraryBootstrapHost};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_bae_kit_views::{
    control::Control, error_details_opener, focus::kept_focus, shot_elements::shown_text,
    ButtonAction, ButtonKind, ButtonSize, ButtonTone, GpuiButton, GpuiSpinner, Presentations,
};
use bae_gpui_components::GpuiProgressContainer;
use gpui::{
    div, AnyElement, App, AppContext, Context, Entity, IntoElement, ParentElement, Render,
    SharedString, Styled, Subscription, Window,
};

/// Where a restore or a join stands while it counts no step, and what it waits on.
pub(crate) struct GpuiWelcomeBootstrapStatus<H: LibraryBootstrapHost> {
    bootstrap: Entity<LibraryBootstrap<H>>,
    /// What shows until core says where the call stands.
    waiting: Waiting,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    stack: Entity<Presentations>,
    _subscriptions: [Subscription; 3],
}

/// What a call's status shows before core says where it stands.
pub(crate) enum Waiting {
    /// It is connecting to the library's storage.
    Connecting,
    /// It is loading the library on this computer again from there.
    Resetting(BridgeStoredAt),
}

/// The view of the steps of a reset that loads the library from `from`, which shows where the
/// reset stands while no step runs.
pub fn reset_progress<H: LibraryBootstrapHost>(
    bootstrap: &Entity<LibraryBootstrap<H>>,
    from: BridgeStoredAt,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    stack: Entity<Presentations>,
    cx: &mut App,
) -> Option<Entity<GpuiProgressContainer>> {
    let status = cx.new(|cx| {
        GpuiWelcomeBootstrapStatus::new(
            bootstrap.clone(),
            Waiting::Resetting(from),
            theme.clone(),
            strings.clone(),
            stack,
            cx,
        )
    });
    following_progress(bootstrap, status, strings, theme, cx)
}

/// The progress of what `bootstrap` runs, with `status` over its bar, none once it ran.
pub(crate) fn following_progress<H: LibraryBootstrapHost>(
    bootstrap: &Entity<LibraryBootstrap<H>>,
    status: Entity<GpuiWelcomeBootstrapStatus<H>>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    cx: &mut App,
) -> Option<Entity<GpuiProgressContainer>> {
    bootstrap.update(cx, |bootstrap, cx| {
        let steps = bootstrap.steps()?;
        Some(GpuiProgressContainer::following_steps(
            move |_, _| status.clone().into_any_element(),
            steps,
            strings,
            theme,
            cx,
        ))
    })
}

impl<H: LibraryBootstrapHost> GpuiWelcomeBootstrapStatus<H> {
    pub(crate) fn new(
        bootstrap: Entity<LibraryBootstrap<H>>,
        waiting: Waiting,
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
        Self { bootstrap, waiting, theme, strings, stack, _subscriptions: subscriptions }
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
        let failure = record.reason.display_error(strings);
        let reason: SharedString = failure.line.clone().into();
        let details_label = text!(strings, Localizable, "Details").into_owned();
        let open = error_details_opener(
            &failure,
            subject.clone(),
            Some(reason.clone()),
            self.stack.downgrade(),
            &self.strings,
        );
        let details = open.map(|open| {
            let focus = kept_focus(("welcome-pending-details", index), window, cx);
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(("welcome-pending-details", index), details_label, &focus),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| open(window, cx),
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
                    .child(shown_text(subject, cx))
                    .child(
                        GpuiThemeTextStyle::DETAIL
                            .styled_div(true)
                            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                            .child(shown_text(reason, cx)),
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
        let bootstrap = self.bootstrap.read(cx);
        let status = bootstrap.status().cloned();
        let spinner = |label: String| GpuiSpinner::new(label, theme).into_any_element();
        let resetting = match &self.waiting {
            Waiting::Resetting(from) => Some(from),
            Waiting::Connecting => None,
        };
        if let Some(from) = resetting.filter(|_| bootstrap.state().is_none()) {
            let running = bridge_reset_words(from.clone()).running;
            return spinner(strings.message(&running).into_owned());
        }
        // A restore or a join draws its Cancel on its own screen; a reset's screen is these
        // steps alone.
        let cancel = (resetting.is_some() && bootstrap.cancellable())
            .then(|| text!(strings, Localizable, "Cancel").into_owned());
        let content = match status {
            None | Some(BridgeBootstrapStatus::WaitingForApproval { .. }) => {
                div().into_any_element()
            }
            Some(BridgeBootstrapStatus::SigningIn { provider }) => {
                let name = provider.display_name(strings);
                spinner(
                    text!(strings, Localizable, "Signing in to %@ in your browser…", name)
                        .into_owned(),
                )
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
        };
        let Some(label) = cancel else { return content };
        let focus = kept_focus("reset-sign-in-cancel", window, cx);
        let bootstrap = self.bootstrap.clone();
        let cancel =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("reset-sign-in-cancel", label, &focus),
                    theme,
                    ButtonAction::Press,
                    move |_, cx| bootstrap.read(cx).cancel(),
                    cx,
                );
        div()
            .flex()
            .flex_col()
            .items_center()
            .gap(ThemeSpace::SECTION)
            .child(content)
            .child(cancel)
            .into_any_element()
    }
}
