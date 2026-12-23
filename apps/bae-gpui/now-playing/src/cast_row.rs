//! A list of receivers, wherever bae lists them.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::ProductName,
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace,
    },
    BridgeCastReceiver, BridgeListedCastReceiver, BridgeRendererKind,
};
use bae_gpui_bae_kit_services::cast_start::Connecting;
use bae_gpui_bae_kit_views::{
    control::{symbol, Control},
    shot_elements::shot_text,
    AnchorBounds, ButtonAction, ButtonKind, ButtonSize, GpuiButton, GpuiItem, GpuiMenuItem,
    GpuiSpinner, MenuEntry, MenuLines, Presentations, WindowAction,
};
use bae_gpui_components::{GpuiMoreMenu, MoreMenuLook};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, Div, ElementId, Entity, FocusHandle,
    InteractiveElement, IntoElement, ParentElement, RenderOnce, Role, SharedString, Styled, Window,
};

use crate::cast_receiver_details::CastReceiverDetails;

/// Casts to a receiver.
pub type CastReceiverAction = Rc<dyn Fn(&BridgeCastReceiver, &mut Window, &mut App)>;

/// Where receivers are listed, which decides how a row ends.
#[derive(Clone)]
pub enum CastRowPlace {
    /// The Play on popover, opened to pick a receiver or stop.
    Picker,
    /// Settings → Playback, whose rows open a menu and a receiver's details over the window.
    Page { stack: Entity<Presentations> },
}

/// Where the row's receiver stands in the list, and what the row offers.
enum CastRowRole {
    /// Playback is on it, and the row offers Disconnect.
    Casting { on_disconnect: WindowAction },
    /// Discovery found it, and pressing the row plays on it.
    Found { on_cast: WindowAction },
}

/// What bae waits on while it connects to the row's receiver.
#[derive(Clone, Copy)]
enum CastRowWait {
    /// The receiver to answer.
    Connecting,
    /// The receiver's owner to accept bae on it.
    OwnerDeciding,
}

/// The rows of a receiver list, in the order core lists the receivers, the receiver of the cast
/// `connecting` saying so on its row.
pub struct GpuiCastRows<'a> {
    pub place: CastRowPlace,
    /// The receivers core lists, which a row's open details follow.
    pub receivers: Entity<Vec<BridgeListedCastReceiver>>,
    pub connecting: Option<&'a Connecting>,
    pub on_cast: CastReceiverAction,
    pub on_disconnect: WindowAction,
    pub theme: Entity<GpuiWindowTheme>,
    pub strings: Entity<Strings>,
}

impl GpuiCastRows<'_> {
    /// One element for each receiver, for the list's container to stack.
    pub fn elements(self, cx: &App) -> Vec<AnyElement> {
        self.receivers
            .read(cx)
            .iter()
            .map(|listed| {
                let role = if listed.is_casting {
                    CastRowRole::Casting { on_disconnect: self.on_disconnect.clone() }
                } else {
                    let (receiver, on_cast) = (listed.receiver.clone(), self.on_cast.clone());
                    CastRowRole::Found {
                        on_cast: Rc::new(move |window, cx| on_cast(&receiver, window, cx)),
                    }
                };
                let wait = self
                    .connecting
                    .filter(|connecting| connecting.receiver.id == listed.receiver.id)
                    .map(|connecting| {
                        if connecting.owner_deciding {
                            CastRowWait::OwnerDeciding
                        } else {
                            CastRowWait::Connecting
                        }
                    });
                GpuiCastRow {
                    receiver: listed.receiver.clone(),
                    receivers: self.receivers.clone(),
                    role,
                    place: self.place.clone(),
                    wait,
                    theme: self.theme.clone(),
                    strings: self.strings.clone(),
                }
                .into_any_element()
            })
            .collect()
    }
}

/// A receiver: its kind's glyph, its name, then its kind under it, or "Playing" for the receiver
/// playback is on. While bae connects to the receiver, the row says what it waits on in italic in
/// place of its kind, with a spinner before its end.
///
/// In the Play on popover, the row of the receiver playing ends in Disconnect. In the Playback
/// settings every row ends in a ⋯ menu with Details and, on the receiver playing, Disconnect. Any
/// other row casts to its receiver when pressed.
#[derive(IntoElement)]
struct GpuiCastRow {
    receiver: BridgeCastReceiver,
    receivers: Entity<Vec<BridgeListedCastReceiver>>,
    role: CastRowRole,
    place: CastRowPlace,
    wait: Option<CastRowWait>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
}

impl RenderOnce for GpuiCastRow {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let id = self.receiver.id.clone();
        // The focus of the row's button: the row itself or its Disconnect.
        let focus = kept_focus(format!("cast-focus-{id}"), window, cx);
        let theme = self.theme.read(cx).theme();
        let more = match &self.place {
            CastRowPlace::Picker => None,
            CastRowPlace::Page { stack } => {
                let disconnect = match &self.role {
                    CastRowRole::Casting { on_disconnect } => Some(on_disconnect.clone()),
                    CastRowRole::Found { .. } => None,
                };
                Some(
                    MoreMenu {
                        receiver_id: self.receiver.id.clone(),
                        receivers: self.receivers.clone(),
                        disconnect,
                        stack: stack.clone(),
                        theme: self.theme.clone(),
                        strings: self.strings.clone(),
                    }
                    .element(theme, window, cx),
                )
            }
        };
        let strings = self.strings.read(cx);
        let direction = TextDirection::translated(strings);
        let casting = matches!(self.role, CastRowRole::Casting { .. });
        let secondary = theme.color(GpuiThemeColor::TEXT_SECONDARY);
        let waiting = self.wait.map(|wait| match wait {
            CastRowWait::Connecting => text!(strings, Localizable, "cast.receiver.connecting"),
            CastRowWait::OwnerDeciding => {
                text!(strings, Localizable, "Accept on %@…", self.receiver.name)
            }
        });
        let (second_line, color) = match waiting {
            Some(words) => (SharedString::from(words), secondary),
            None if casting => {
                (text!(strings, Localizable, "cast.receiver.playing").into(), theme.accent())
            }
            None => (self.receiver.kind.product_name().into(), secondary),
        };
        let lines = div()
            .flex()
            .flex_col()
            .child(
                GpuiThemeTextStyle::ROW_TITLE
                    .styled_div(true)
                    .line_clamp(2)
                    .text_ellipsis()
                    .child(shot_text(self.receiver.name.clone(), cx)),
            )
            .child(
                GpuiThemeTextStyle::DETAIL
                    .styled_div(true)
                    .text_color(color)
                    .when(self.wait.is_some(), |line| line.italic())
                    .child(shot_text(second_line.clone(), cx)),
            );
        // A found row is one button, whose name already says what it waits on.
        let spinner = self.wait.map(|_| {
            let spinner = if casting {
                GpuiSpinner::unnamed(strings, theme)
            } else {
                GpuiSpinner::unread(theme)
            };
            let spinner_id = format!("spinner-{id}");
            div().debug_selector(|| spinner_id).child(spinner).into_any_element()
        });
        let icon = symbol(
            kind_symbol(self.receiver.kind),
            GpuiThemeIcon::MEDIUM.symbol_size(),
            if casting { theme.accent() } else { secondary },
        );
        let item = |ends: [Option<AnyElement>; 2]| {
            let mut item = GpuiItem::new(lines.into_any_element());
            item.lead = Some(icon.into_any_element());
            item.center_lead = true;
            item.center_trail = true;
            item.trail = ends.iter().any(Option::is_some).then(|| {
                direction
                    .row(div())
                    .items_center()
                    .gap(ThemeSpace::RELATED)
                    .children(ends.into_iter().flatten())
                    .into_any_element()
            });
            item.element(theme, direction)
        };
        // The name a screen reader reads for a row that casts: the receiver's name and its second
        // line, without the spinner of a wait.
        let cast_button = |view: Div, on_cast: WindowAction| {
            let name = text!(
                strings,
                Localizable,
                "cast.receiver.button",
                self.receiver.name,
                second_line
            );
            let control = Control::new(element_id(format!("cast-{id}")), name, &focus);
            let view = control.element(view, Role::Button, theme);
            control.pressed_button(view, true, move |window, cx| on_cast(window, cx), cx)
        };
        // The popover's rows sit in from its edges, and a settings box insets its own.
        let in_picker = |view: Div| {
            view.w_full().px(ThemeSpace::GROUP).py(ThemeSpace::RELATED + ThemeSpace::LINE)
        };
        match (self.role, more) {
            (CastRowRole::Found { on_cast }, None) => {
                cast_button(in_picker(div()).child(item([spinner, None])), on_cast)
            }
            (CastRowRole::Casting { on_disconnect }, None) => {
                let disconnect = GpuiButton {
                    kind: ButtonKind::Borderless,
                    size: ButtonSize::Small,
                    ..Default::default()
                }
                .element(
                    Control::new(
                        element_id(format!("disconnect-{id}")),
                        text!(strings, Localizable, "Disconnect"),
                        &focus,
                    ),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| on_disconnect(window, cx),
                    cx,
                );
                in_picker(div()).child(item([spinner, Some(disconnect)])).into_any_element()
            }
            (CastRowRole::Casting { .. }, Some(more)) => {
                div().w_full().child(item([spinner, Some(more)])).into_any_element()
            }
            (CastRowRole::Found { on_cast }, Some(more)) => direction
                .row(div())
                .w_full()
                .items_center()
                .gap(ThemeSpace::RELATED)
                .child(cast_button(div().flex_1().min_w_0().child(item([spinner, None])), on_cast))
                .child(more)
                .into_any_element(),
        }
    }
}

/// The ⋯ menu of a row in the Playback settings, and where its button is, for the details that open
/// under it.
struct MoreMenu {
    receiver_id: String,
    receivers: Entity<Vec<BridgeListedCastReceiver>>,
    disconnect: Option<WindowAction>,
    stack: Entity<Presentations>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
}

impl MoreMenu {
    fn element(self, theme: GpuiTheme, window: &mut Window, cx: &mut App) -> AnyElement {
        let id = self.receiver_id.clone();
        let focus = kept_focus(format!("more-focus-{id}"), window, cx);
        let anchor = window
            .use_keyed_state(element_id(format!("more-anchor-{id}")), cx, |_, _| {
                AnchorBounds::default()
            })
            .read(cx)
            .clone();
        let name = text!(self.strings.read(cx), Localizable, "More");
        let record = anchor.record();
        let stack = self.stack.clone();
        let entries: MenuLines = Rc::new(move |cx| {
            let strings = self.strings.read(cx);
            let (receiver_id, receivers, theme) =
                (self.receiver_id.clone(), self.receivers.clone(), self.theme.clone());
            let (strings_entity, stack, anchor) =
                (self.strings.clone(), self.stack.clone(), anchor.clone());
            let mut entries = vec![MenuEntry::Item(GpuiMenuItem::new(
                text!(strings, Localizable, "Details…"),
                move |window, cx| {
                    CastReceiverDetails::open(
                        receiver_id.clone(),
                        receivers.clone(),
                        theme.clone(),
                        strings_entity.clone(),
                        anchor.get(),
                        &stack,
                        window,
                        cx,
                    );
                },
            ))];
            if let Some(disconnect) = self.disconnect.clone() {
                entries.push(MenuEntry::Item(GpuiMenuItem::new(
                    text!(strings, Localizable, "Disconnect"),
                    move |window, cx| disconnect(window, cx),
                )));
            }
            entries
        });
        let button = GpuiMoreMenu {
            control: Control::new(element_id(format!("more-{id}")), name, &focus),
            look: MoreMenuLook::Plain,
            concealed: false,
            entries,
            stack,
            theme,
        };
        div().relative().flex().child(button).child(record).into_any_element()
    }
}

fn element_id(name: String) -> ElementId {
    ElementId::Name(name.into())
}

/// The focus handle the window keeps under `name` while the row is drawn.
fn kept_focus(name: String, window: &mut Window, cx: &mut App) -> FocusHandle {
    window.use_keyed_state(element_id(name), cx, |_, cx| cx.focus_handle()).read(cx).clone()
}

fn kind_symbol(kind: BridgeRendererKind) -> &'static str {
    match kind {
        BridgeRendererKind::Cast => "speaker.svg",
        BridgeRendererKind::Dlna => "tv.svg",
        BridgeRendererKind::AirPlay => "airplay.svg",
    }
}
