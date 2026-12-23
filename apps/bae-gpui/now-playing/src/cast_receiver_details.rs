//! A receiver's details, in a popover off its row in the Playback settings.

use bae_gpui_bae_kit::{
    bridge_words::ProductName,
    strings::Strings,
    text,
    theme::{GpuiWindowTheme, ThemeSpace},
    BridgeCastReceiver,
};
use bae_gpui_bae_kit_views::{
    view_work_counter::ViewWorkCounter, GpuiRow, GpuiSection, PopoverPlacement, PopoverRequest,
    Presentations,
};
use bae_gpui_components::{BoxRow, GpuiBox};
use gpui::{
    div, px, AppContext, Bounds, Context, Entity, FocusHandle, InteractiveElement, IntoElement,
    ParentElement, Pixels, Render, Role, StatefulInteractiveElement, Styled, Window,
};

/// The popover's inset at its sides and bottom.
const INSET: Pixels = px(14.);
/// The width of the box of rows, as the boards draw it.
const CONTENT_WIDTH: Pixels = px(320.);

/// A receiver titled with its name: its type, its model when it states one, and its address.
pub(crate) struct CastReceiverDetails {
    receiver: BridgeCastReceiver,
    theme: Entity<GpuiWindowTheme>,
    strings: Entity<Strings>,
    /// The details have no control, so the view takes the keys.
    focus: FocusHandle,
}

impl CastReceiverDetails {
    /// Open the details of `receiver` under `button`.
    pub(crate) fn open(
        receiver: BridgeCastReceiver,
        theme: Entity<GpuiWindowTheme>,
        strings: Entity<Strings>,
        button: Bounds<Pixels>,
        stack: &Entity<Presentations>,
        window: &mut Window,
        cx: &mut gpui::App,
    ) {
        let focus = cx.focus_handle();
        let content = cx.new(|_| Self { receiver, theme, strings, focus: focus.clone() });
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
        let row = |label, value: &str| {
            let mut row = GpuiRow::new(label);
            row.value = Some(value.to_owned().into());
            BoxRow::Control(row.element(theme, strings, cx))
        };
        let mut rows =
            vec![row(text!(strings, Localizable, "Type"), self.receiver.kind.product_name())];
        if let Some(model) = &self.receiver.model {
            rows.push(row(text!(strings, Localizable, "Model"), model));
        }
        rows.push(row(text!(strings, Localizable, "Address"), &self.receiver.address));
        let section = GpuiSection {
            eyebrow: None,
            title: Some(self.receiver.name.clone().into()),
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
            .aria_label(self.receiver.name.clone())
            .w(CONTENT_WIDTH + INSET * 2.)
            .px(INSET)
            .pt(INSET + ThemeSpace::INLINE)
            .pb(INSET)
            .child(section)
    }
}
