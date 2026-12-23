//! A receiver's details, in a popover off its row in the Playback settings.

use bae_gpui_bae_kit::{
    bridge_words::ProductName,
    strings::Strings,
    text,
    theme::{GpuiWindowTheme, ThemeSpace},
    BridgeListedCastReceiver,
};
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, GpuiRow, GpuiSection, PopoverPlacement, PopoverRequest,
    Presentations,
};
use bae_gpui_components::{BoxRow, GpuiBox};
use gpui::{
    div, px, AppContext, Bounds, Context, Empty, Entity, FocusHandle, InteractiveElement,
    IntoElement, ParentElement, Pixels, Render, Role, StatefulInteractiveElement, Styled, Window,
};

/// The popover's inset at its sides and bottom.
const INSET: Pixels = px(14.);
/// The width of the box of rows, as the boards draw it.
const CONTENT_WIDTH: Pixels = px(320.);

/// A receiver titled with its name: its type, its model when it states one, and its address. The
/// details follow the list the receiver's row comes from. When the receiver leaves the list, its
/// row's ⋯ button goes, and the popover closes with its button.
pub(crate) struct CastReceiverDetails {
    receiver_id: String,
    receivers: Entity<Vec<BridgeListedCastReceiver>>,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    /// The details have no control, so the view takes the keys.
    focus: FocusHandle,
}

impl CastReceiverDetails {
    /// Open the details of the receiver `receiver_id` of `receivers` under `button`.
    pub(crate) fn open(
        receiver_id: String,
        receivers: Entity<Vec<BridgeListedCastReceiver>>,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        button: Bounds<Pixels>,
        stack: &Entity<Presentations>,
        window: &mut Window,
        cx: &mut gpui::App,
    ) {
        let focus = cx.focus_handle();
        let content = cx.new(|cx| {
            cx.observe(&receivers, |_, _, cx| cx.notify()).detach();
            Self { receiver_id, receivers, theme, strings, focus: focus.clone() }
        });
        let request = PopoverRequest {
            anchor: button,
            placement: PopoverPlacement::Trailing,
            width: CONTENT_WIDTH + INSET * 2.,
            flush: true,
            content: content.into(),
            focus,
        };
        stack.update(cx, |stack, cx| stack.open_popover(request, window, cx));
    }
}

impl Render for CastReceiverDetails {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let receivers = self.receivers.read(cx);
        // The list drops a receiver one frame before the popover closes with its button.
        let Some(listed) = receivers.iter().find(|listed| listed.receiver.id == self.receiver_id)
        else {
            return Empty.into_any_element();
        };
        let receiver = &listed.receiver;
        let row = |label, value: &str| {
            let mut row = GpuiRow::new(label);
            row.value = Some(value.to_owned().into());
            row.wraps_value = true;
            BoxRow::Control(row.element(theme, strings, cx))
        };
        let mut rows = vec![row(text!(strings, Localizable, "Type"), receiver.kind.product_name())];
        if let Some(model) = &receiver.model {
            rows.push(row(text!(strings, Localizable, "Model"), model));
        }
        rows.push(row(text!(strings, Localizable, "Address"), &receiver.address));
        let section = GpuiSection {
            eyebrow: None,
            title: Some(receiver.name.clone().into()),
            content: GpuiBox { rows, empty: None }
                .element(theme, strings, window, cx)
                .into_any_element(),
            footer: None,
        }
        .element(theme, cx);
        div()
            .id("cast-receiver-details")
            .debug_selector(|| "cast-receiver-details".into())
            .track_focus(&self.focus)
            .role(Role::Group)
            .aria_label(receiver.name.clone())
            .w(CONTENT_WIDTH + INSET * 2.)
            .px(INSET)
            .pt(INSET + ThemeSpace::INLINE)
            .pb(INSET)
            .child(section)
            .into_any_element()
    }
}
