//! The viewer of a document of a release or a folder, such as a rip log, over the window and its
//! sheets.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings,
    text,
    theme::{GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::shown_text, ButtonAction, ButtonKind, ButtonSize, ButtonTone,
    GpuiButton, GpuiDivider, PresentationId, Presentations, SheetFace, SheetRequest, WindowAction,
};
use bae_gpui_components::{GpuiSheet, LineCut, SelectableText, SheetLayout};
use gpui::{
    div, px, AnyElement, App, Entity, FocusHandle, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, Window,
};

/// The viewer's size, which a smaller window cuts down.
const WIDTH: f32 = 750.;
const HEIGHT: f32 = 600.;

/// A document's name, Done, and its text, which a person can select.
pub struct GpuiDocumentViewer {
    name: SharedString,
    text: SharedString,
    done: WindowAction,
    done_focus: FocusHandle,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
}

impl GpuiDocumentViewer {
    /// Opens the viewer over `stack`'s window, with the keys on Done. Done and Escape run
    /// `done`, which withdraws the viewer.
    pub fn present(
        stack: &Entity<Presentations>,
        name: SharedString,
        text: SharedString,
        done: WindowAction,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        window: &mut Window,
        cx: &mut App,
    ) -> PresentationId {
        let done_focus = cx.focus_handle().tab_stop(true);
        let viewer =
            Self { name, text, done: done.clone(), done_focus: done_focus.clone(), strings, theme };
        let face: SheetFace = Rc::new(move |covered, window, cx| viewer.face(covered, window, cx));
        let request = SheetRequest {
            face,
            focus: done_focus,
            cancel: Some(done),
            scrim: true,
            independent: false,
        };
        stack.update(cx, |stack, cx| stack.open_sheet(request, window, cx))
    }

    fn face(&self, covered: bool, window: &mut Window, cx: &mut App) -> AnyElement {
        let theme = self.theme.read(cx).theme();
        let strings = self.strings.read(cx);
        let done = self.done.clone();
        let done =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(
                        "document-done",
                        text!(strings, Localizable, "Done").into_owned(),
                        &self.done_focus,
                    ),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| done(window, cx),
                    cx,
                );
        let name = GpuiThemeTextStyle::BODY
            .styled_div(true)
            .min_w_0()
            .overflow_hidden()
            .whitespace_nowrap()
            .text_overflow(LineCut::FileName.overflow())
            .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
            .child(shown_text(self.name.clone(), cx));
        let header = div()
            .flex()
            .flex_none()
            .items_center()
            .justify_between()
            .gap(ThemeSpace::RELATED)
            .px(ThemeSpace::EDGE)
            .py(ThemeSpace::RELATED)
            .child(name)
            .child(done);
        let body = GpuiThemeTextStyle::MONO
            .styled_div(true)
            .id("document-text")
            .flex_1()
            .min_h_0()
            .overflow_y_scroll()
            .p(ThemeSpace::EDGE)
            .child(SelectableText {
                id: "document-selectable-text".into(),
                text: self.text.clone(),
                cut: None,
                single_line: false,
                theme,
            });
        let content = div()
            .flex()
            .flex_col()
            .size_full()
            .min_h_0()
            .child(header)
            .child(GpuiDivider::horizontal().element(theme, window))
            .child(body)
            .into_any_element();
        GpuiSheet {
            width: px(WIDTH),
            layout: SheetLayout::Fixed { height: px(HEIGHT), name: Some(self.name.clone()) },
            content,
            footer: None,
            theme,
            dimmed: covered,
        }
        .into_any_element()
    }
}
