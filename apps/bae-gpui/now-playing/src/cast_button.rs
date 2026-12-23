//! The playback bar's Play on control, the popover it opens, and the search for receivers that
//! popover runs while it is open.

use std::{rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure, StatusTone},
    strings::Strings,
    text,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace,
    },
    BridgeBrowsingFor, BridgeCastReceiver, BridgeError, BridgeListedCastReceiver,
};
use bae_gpui_bae_kit_services::{
    cast_start::{Attempt, Connecting},
    Cast, CastStart, CastStore,
};
use bae_gpui_bae_kit_views::{
    control::Control, error_details_alert, shot_elements::shot_text,
    view_work_counter::ViewWorkCounter, AnchorBounds, ButtonAction, GpuiDivider,
    GpuiErrorDetailsText, GpuiErrorLine, GpuiEyebrow, GpuiNotice, NoticeButtons, NoticeDetails,
    NoticeHeading, NoticeLook, NoticeOpening, NoticeRow, PopoverPlacement, PopoverRequest,
    PresentationId, Presentations, WindowAction,
};
use bae_gpui_components::{GpuiIconButton, IconButtonLook};
use gpui::{
    div, px, App, AppContext, Bounds, Context, Div, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Pixels, Render, RenderOnce, Role, SharedString,
    StatefulInteractiveElement, Styled, Window,
};

use crate::{CastReceiverAction, CastRowPlace, GpuiCastRows};

/// What the Play on control and its popover take from their host.
pub struct CastControls<C> {
    cast: Arc<C>,
    store: CastStore,
    start: Entity<CastStart>,
    /// The window's stack, which shows the popover.
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
}

impl<C> CastControls<C> {
    pub fn new(
        cast: Arc<C>,
        store: CastStore,
        start: Entity<CastStart>,
        stack: Entity<Presentations>,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
    ) -> Self {
        Self { cast, store, start, stack, theme, strings }
    }
}

// A derive would ask that the cast service clone too, which its `Arc` does not need.
impl<C> Clone for CastControls<C> {
    fn clone(&self) -> Self {
        Self {
            cast: self.cast.clone(),
            store: self.store.clone(),
            start: self.start.clone(),
            stack: self.stack.clone(),
            theme: self.theme.clone(),
            strings: self.strings.clone(),
        }
    }
}

/// A speaker, in the accent while a receiver plays, that opens the receiver picker. Removing it
/// closes its popover.
#[derive(IntoElement)]
pub struct GpuiCastButton<C: Cast>(CastControls<C>);

impl<C: Cast> GpuiCastButton<C> {
    pub fn new(controls: CastControls<C>) -> Self {
        Self(controls)
    }
}

impl<C: Cast> RenderOnce for GpuiCastButton<C> {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        // The window keeps the view while the button is drawn, and drops it when it is not.
        window.use_keyed_state("cast-button", cx, |window, cx| CastButton::new(self.0, window, cx))
    }
}

struct CastButton<C: Cast> {
    controls: CastControls<C>,
    focus: FocusHandle,
    anchor: AnchorBounds,
    /// The popover this button opened last.
    picker: Option<PresentationId>,
}

impl<C: Cast> CastButton<C> {
    fn new(controls: CastControls<C>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        cx.observe(controls.store.status(), |_, _, cx| cx.notify()).detach();
        cx.observe(&controls.start, |_, _, cx| cx.notify()).detach();
        cx.on_release_in(window, |button, window, cx| {
            if let Some(picker) = button.picker.take() {
                button.controls.stack.update(cx, |stack, cx| stack.withdraw(picker, window, cx));
            }
        })
        .detach();
        Self { controls, focus: cx.focus_handle(), anchor: AnchorBounds::default(), picker: None }
    }

    fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.picker = CastPicker::open(self.controls.clone(), self.anchor.get(), window, cx);
    }
}

/// The receiver bae is connecting to, and what to do on it while its owner decides, else the one
/// playing, else what the button does.
fn help(casting: Option<&str>, connecting: Option<&Connecting>, strings: &Strings) -> SharedString {
    if let Some(connecting) = connecting {
        let name = &connecting.receiver.name;
        return if connecting.owner_deciding {
            text!(strings, Localizable, "Accept on %@…", name).into()
        } else {
            text!(strings, Localizable, "Connecting to %@…", name).into()
        };
    }
    match casting {
        Some(name) => text!(strings, Localizable, "Playing on %@", name).into(),
        None => text!(strings, Localizable, "Play on…").into(),
    }
}

impl<C: Cast> Render for CastButton<C> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.controls.theme.read(cx).theme();
        let strings = self.controls.strings.read(cx);
        let casting = self.controls.store.casting_device_name(cx);
        let connecting = self.controls.start.read(cx).connecting();
        let active = casting.is_some();
        let button = cx.weak_entity();
        let control = GpuiIconButton {
            control: Control::new(
                "cast",
                text!(strings, Localizable, "Play on…").into_owned(),
                &self.focus,
            ),
            icon: if active { "speaker_fill.svg" } else { "speaker.svg" },
            icon_size: GpuiThemeIcon::LARGE,
            help: Some(help(casting, connecting, strings)),
            value: None,
            look: IconButtonLook::Hover { active, faint: false },
            theme,
        }
        .element(
            ButtonAction::Press,
            move |window, cx| {
                // A removed button opens nothing.
                drop(button.update(cx, |button, cx| button.open(window, cx)));
            },
            cx,
        );
        div().relative().flex().child(control).child(self.anchor.record())
    }
}

/// The popover's content, headed Play on: why the last receiver stopped when its link was lost,
/// then each receiver once, the one cast to first with Disconnect, the one bae is connecting to
/// saying so on its row.
pub struct GpuiCastPopover<'a> {
    pub receivers: &'a [BridgeListedCastReceiver],
    /// Whether the picker lists nothing, as its own read says.
    pub lists_nothing: bool,
    pub ended_failure: Option<&'a DisplayError>,
    /// Why bae could not read the receivers, which shows in the list's place.
    pub read_failure: Option<SharedString>,
    pub connecting: Option<&'a Connecting>,
    pub on_cast: CastReceiverAction,
    pub on_disconnect: WindowAction,
    pub stack: Entity<Presentations>,
    /// The focus of the Details button of `ended_failure`.
    pub details: &'a FocusHandle,
    pub theme: Entity<GpuiWindowTheme>,
    pub strings: Entity<Strings>,
}

impl GpuiCastPopover<'_> {
    pub const WIDTH: Pixels = px(260.);

    pub fn element(self, window: &Window, cx: &App) -> Div {
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let line = || div().py(ThemeSpace::COMPACT).px(ThemeSpace::GROUP);
        let popover = div()
            .w(Self::WIDTH)
            .flex()
            .flex_col()
            .gap(ThemeSpace::COMPACT)
            .pt(ThemeSpace::COMPACT)
            .px(ThemeSpace::INLINE)
            .pb(ThemeSpace::GROUP)
            .child(div().pt(ThemeSpace::GROUP).px(ThemeSpace::GROUP).child(
                GpuiEyebrow(text!(strings, Localizable, "Play on").into()).element(theme, cx),
            ))
            .children(self.ended_failure.map(|failure| {
                let notice =
                    ended_notice(failure, self.stack, self.details, &self.strings, theme, cx);
                div()
                    .flex()
                    .flex_col()
                    .gap(ThemeSpace::COMPACT)
                    .child(div().py(ThemeSpace::LINE).child(notice))
                    .child(GpuiDivider::horizontal().element(theme, window))
            }));
        if let Some(failure) = self.read_failure {
            return popover.child(line().child(GpuiErrorLine::element(
                "cast-read-failure",
                failure,
                theme,
                cx,
            )));
        }
        if self.lists_nothing {
            let words: SharedString = text!(strings, Localizable, "No receivers found").into();
            return popover.child(
                line().child(
                    GpuiThemeTextStyle::BODY
                        .styled_div(true)
                        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                        .child(shot_text(words, cx)),
                ),
            );
        }
        let rows = GpuiCastRows {
            place: CastRowPlace::Picker,
            receivers: self.receivers,
            connecting: self.connecting,
            on_cast: self.on_cast,
            on_disconnect: self.on_disconnect,
            theme: self.theme.clone(),
            strings: self.strings.clone(),
        }
        .elements();
        popover.children(rows)
    }
}

/// The warning that says the last receiver stopped, with the causes behind its Details.
fn ended_notice(
    failure: &DisplayError,
    stack: Entity<Presentations>,
    details: &FocusHandle,
    strings: &Entity<Strings>,
    theme: GpuiTheme,
    cx: &App,
) -> gpui::AnyElement {
    let title = SharedString::from(failure.line.clone());
    let mut notice = GpuiNotice::new(
        "cast-ended",
        NoticeHeading::Line(title.clone()),
        StatusTone::Warning,
        NoticeLook::Filled(NoticeRow { buttons: NoticeButtons::Inline, dismiss: None }),
    );
    // A failure with no causes says all it has in its line.
    if let Some(causes) = GpuiErrorDetailsText::from_failure(failure, &title) {
        let words = strings.clone();
        notice.details = Some(NoticeDetails {
            opening: NoticeOpening::Button,
            focus: details.clone(),
            tab_stop: true,
            open: Rc::new(move |window, cx| {
                let alert =
                    error_details_alert(causes.clone(), title.clone(), None, words.read(cx));
                stack.update(cx, |stack, cx| stack.open_alert(alert, window, cx));
            }),
        });
    }
    notice.element(theme, strings.read(cx), cx)
}

/// The open popover's view. It looks for receivers for as long as it is open, and closes when the
/// cast it started connects. Closing it leaves a cast connecting.
struct CastPicker<C: Cast> {
    controls: CastControls<C>,
    /// The popover takes the keys, since a list of nothing has no control.
    focus: FocusHandle,
    details: FocusHandle,
    presented: Option<PresentationId>,
    /// The start this popover began. It closes when that one connects, not when one an earlier
    /// popover began does.
    asked: Option<Attempt>,
}

impl<C: Cast> CastPicker<C> {
    /// Open the popover over `button`, and say which entry of the window's stack it is.
    fn open(
        controls: CastControls<C>,
        button: Bounds<Pixels>,
        window: &mut Window,
        cx: &mut App,
    ) -> Option<PresentationId> {
        let stack = controls.stack.clone();
        let picker = cx.new(|cx| Self::new(controls, window, cx));
        let request = PopoverRequest {
            anchor: button,
            placement: PopoverPlacement::Above,
            width: GpuiCastPopover::WIDTH,
            flush: true,
            content: picker.clone().into(),
            focus: picker.read(cx).focus.clone(),
        };
        let presented = stack.update(cx, |stack, cx| stack.open_popover(request, window, cx));
        picker.update(cx, |picker, _| picker.presented = presented);
        presented
    }

    fn new(controls: CastControls<C>, window: &mut Window, cx: &mut Context<Self>) -> Self {
        controls.cast.start_discovery(BridgeBrowsingFor::Picker);
        // Every way the popover closes drops its view.
        cx.on_release(|picker, _| picker.controls.cast.stop_discovery(BridgeBrowsingFor::Picker))
            .detach();
        let store = &controls.store;
        cx.observe(store.receivers(), |_, _, cx| cx.notify()).detach();
        cx.observe(store.lists_nothing(), |_, _, cx| cx.notify()).detach();
        cx.observe(store.status(), |_, _, cx| cx.notify()).detach();
        cx.observe(store.receivers_read_failure(), |_, _, cx| cx.notify()).detach();
        cx.observe(store.lists_nothing_read_failure(), |_, _, cx| cx.notify()).detach();
        cx.observe_in(&controls.start, window, |picker, start, window, cx| {
            if start.read(cx).did_start(picker.asked) {
                picker.close(window, cx);
            }
            cx.notify();
        })
        .detach();
        Self {
            controls,
            focus: cx.focus_handle(),
            details: cx.focus_handle(),
            presented: None,
            asked: None,
        }
    }

    fn close(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if let Some(presented) = self.presented.take() {
            self.controls.stack.update(cx, |stack, cx| stack.withdraw(presented, window, cx));
        }
    }

    fn cast(&mut self, receiver: BridgeCastReceiver, cx: &mut Context<Self>) {
        self.asked = Some(self.controls.start.update(cx, |start, cx| start.cast(receiver, cx)));
    }

    fn disconnect(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.controls.cast.clone().stop_casting();
        self.close(window, cx);
    }
}

impl<C: Cast> Render for CastPicker<C> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let (casting, disconnecting) = (cx.weak_entity(), cx.weak_entity());
        let strings = self.controls.strings.read(cx);
        let store = &self.controls.store;
        let ended = store.ended_failure(cx).map(|(device, detail)| {
            let line = text!(strings, Core, "core.cast.ended", device.name).into_owned();
            DisplayError { detail: Some(detail.to_owned()), ..DisplayError::new(line) }
        });
        let read_failure = store
            .receivers_read_failure()
            .read(cx)
            .as_ref()
            .or(store.lists_nothing_read_failure().read(cx).as_ref())
            .and_then(|error: &BridgeError| error.localized_line(strings))
            .map(SharedString::from);
        let name = text!(strings, Localizable, "Play on").into_owned();
        let popover = GpuiCastPopover {
            receivers: store.receivers().read(cx),
            lists_nothing: *store.lists_nothing().read(cx),
            ended_failure: ended.as_ref(),
            read_failure,
            connecting: self.controls.start.read(cx).connecting(),
            on_cast: Rc::new(move |receiver, _, cx| {
                // A popover that closed starts nothing.
                drop(casting.update(cx, |picker, cx| picker.cast(receiver.clone(), cx)));
            }),
            on_disconnect: Rc::new(move |window, cx| {
                drop(disconnecting.update(cx, |picker, cx| picker.disconnect(window, cx)));
            }),
            stack: self.controls.stack.clone(),
            details: &self.details,
            theme: self.controls.theme.clone(),
            strings: self.controls.strings.clone(),
        }
        .element(window, cx);
        div()
            .id("cast-popover")
            .debug_selector(|| "cast-popover".into())
            .track_focus(&self.focus)
            .role(Role::Group)
            .aria_label(name)
            .child(popover)
    }
}
