use std::{borrow::Cow, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure, StatusTone},
    strings::Strings,
    text,
    theme::{GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, ThemeRadius, ThemeSpace},
    BridgeRestoreCodeShare,
};
use bae_gpui_bae_kit_services::{RestoreCodeReveal, RestoreCodeState};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::labelled_image, ButtonAction, ButtonKind, GpuiButton,
    GpuiNotice, GpuiSection, GpuiSpinner, NoticeDetails, NoticeHeading, NoticeLook, NoticeOpening,
    Pasteboard,
};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, Entity, IntoElement, ParentElement, SharedString,
    Styled, Window,
};

use crate::{GpuiNote, SelectableText};

type PrintCode = Rc<dyn Fn(&str, &mut Window, &mut App)>;
type OpenFailure = Rc<dyn Fn(&DisplayError, &mut Window, &mut App)>;

/// The person's restore code in Settings: masked until they show it, with Copy
/// and Print. The screen owns `reveal`, opens it with the screen and closes it
/// when the screen goes away.
pub struct GpuiRestoreCode {
    pub reveal: Entity<RestoreCodeReveal>,
    /// The screen's heading over the section.
    pub title: Option<SharedString>,
    /// An S3 library opens only with an access key, which the code does not
    /// carry.
    pub needs_s3_key: bool,
    /// Prints the code, given in groups of four.
    pub print: PrintCode,
    /// Opens the causes of a failure.
    pub open_details: OpenFailure,
}

/// What a press on the code's row needs.
struct CodeRow {
    share: BridgeRestoreCodeShare,
    shown: bool,
}

impl GpuiRestoreCode {
    pub fn element(
        self,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let mut row = None;
        let content = match self.reveal.read(cx).state() {
            RestoreCodeState::Closed => div().into_any_element(),
            RestoreCodeState::Loading => div()
                .flex()
                .justify_center()
                .child(GpuiSpinner::new(
                    text!(strings, Localizable, "Making your restore code…"),
                    theme,
                ))
                .into_any_element(),
            RestoreCodeState::Masked(share) => {
                row = Some(CodeRow { share: share.clone(), shown: false });
                div().into_any_element()
            }
            RestoreCodeState::Shown(share) => {
                row = Some(CodeRow { share: share.clone(), shown: true });
                div().into_any_element()
            }
            RestoreCodeState::Failed(error) => {
                let error = error.clone();
                self.failure(&error, theme, strings, window, cx)
            }
        };
        let has_code = row.is_some();
        let content = match row {
            Some(row) => self.code_row(row, theme, strings, window, cx),
            None => content,
        };
        let note = |words: Cow<'_, str>| GpuiNote(words.into_owned().into()).element(theme, cx);
        let content = div()
            .flex()
            .flex_col()
            .gap(ThemeSpace::LINE)
            .child(content)
            .when(has_code, |column| {
                column
                    .child(note(text!(
                        strings,
                        Localizable,
                        "Print this code or save it in a password manager. It gets you back into your library if you lose all your devices."
                    )))
                    .children(self.needs_s3_key.then(|| {
                        note(text!(
                            strings,
                            Localizable,
                            "You will also need your S3 access key and secret."
                        ))
                    }))
            })
            .into_any_element();
        // GPUI measures text unwrapped, so without a zero minimum the whole code
        // would set the section's width and push its buttons out of the window.
        GpuiSection { eyebrow: None, title: self.title, content, footer: None }
            .element(theme, cx)
            .w_full()
            .min_w_0()
            .into_any_element()
    }

    fn failure(
        &self,
        error: &bae_gpui_bae_kit::BridgeError,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let Some(error) = error.display_error(strings) else {
            unreachable!("a cancelled generation closes the reveal");
        };
        let focus = window.use_keyed_state("restore-code-details", cx, |_, cx| cx.focus_handle());
        let details = error.detail.is_some().then(|| {
            let open = self.open_details.clone();
            let failure = error.clone();
            NoticeDetails {
                opening: NoticeOpening::Button,
                focus: focus.read(cx).clone(),
                tab_stop: true,
                open: Rc::new(move |window, cx| open(&failure, window, cx)),
            }
        });
        let mut notice = GpuiNotice::new(
            "restore-code-failure",
            NoticeHeading::Line(error.line.into()),
            StatusTone::Danger,
            NoticeLook::Filled,
        );
        notice.details = details;
        notice.element(theme, strings, cx)
    }

    fn code_row(
        &self,
        row: CodeRow,
        theme: GpuiTheme,
        strings: &Strings,
        window: &mut Window,
        cx: &mut App,
    ) -> AnyElement {
        let focus = window.use_keyed_state("restore-code-controls", cx, |_, cx| {
            (cx.focus_handle(), cx.focus_handle(), cx.focus_handle())
        });
        let (show_focus, print_focus, copy_focus) = focus.read(cx).clone();
        let copied = window.use_keyed_state("restore-code-copied", cx, |_, _| false);
        let mono = GpuiThemeTextStyle::MONO;
        let code = if row.shown {
            div()
                .flex_1()
                .min_w_0()
                .child(SelectableText {
                    id: "restore-code".into(),
                    text: row.share.code.clone().into(),
                    cut: None,
                    single_line: false,
                    theme,
                })
                .into_any_element()
        } else {
            masked_code(&row.share.masked_groups, theme, strings, cx)
        };
        let reveal = self.reveal.clone();
        let shown = row.shown;
        let toggle_label = if shown {
            text!(strings, Localizable, "Hide")
        } else {
            text!(strings, Localizable, "Show")
        };
        let toggle = GpuiButton::default().element(
            Control::new("restore-code-show", toggle_label.into_owned(), &show_focus),
            theme,
            ButtonAction::Press,
            move |_, cx| {
                reveal.update(cx, |reveal, cx| {
                    if shown {
                        reveal.hide(cx);
                    } else {
                        reveal.show(cx);
                    }
                });
            },
            cx,
        );
        let print = self.print.clone();
        let printed = row.share.code.clone();
        let print = GpuiButton::default().element(
            Control::new(
                "restore-code-print",
                text!(strings, Localizable, "Print…").into_owned(),
                &print_focus,
            ),
            theme,
            ButtonAction::Press,
            move |window, cx| print(&printed, window, cx),
            cx,
        );
        let was_copied = *copied.read(cx);
        let (icon, copy_label) = if was_copied {
            ("check.svg", text!(strings, Localizable, "Copied"))
        } else {
            ("content_copy.svg", text!(strings, Localizable, "Copy"))
        };
        let full_code = row.share.code;
        let copy = GpuiButton { kind: ButtonKind::Icon(icon), ..Default::default() }.element(
            Control::new("restore-code-copy", copy_label.into_owned(), &copy_focus),
            theme,
            ButtonAction::Press,
            move |_, cx| {
                Pasteboard::copy(&full_code, cx);
                copied.update(cx, |copied, cx| {
                    *copied = true;
                    cx.notify();
                });
            },
            cx,
        );
        mono.styled_div(true)
            .w_full()
            .flex()
            .items_center()
            .gap(ThemeSpace::RELATED)
            .bg(theme.surfaces().surface)
            .rounded(ThemeRadius::CARD)
            .px(ThemeSpace::GROUP)
            .py(ThemeSpace::RELATED + ThemeSpace::LINE)
            .text_color(theme.color(GpuiThemeColor::TEXT_PRIMARY))
            .child(code)
            .child(toggle)
            .child(print)
            .child(copy)
            .into_any_element()
    }
}

/// A picture of the code and not words to read out: the dots say nothing, and
/// the code stays hidden until the person shows it. The last group stays whole
/// when the row is too narrow for every group.
fn masked_code(groups: &[String], theme: GpuiTheme, strings: &Strings, cx: &App) -> AnyElement {
    let (last, head) = groups.split_last().expect("a restore code has groups");
    let drawing = div()
        .flex()
        .min_w_0()
        .gap(ThemeSpace::INLINE)
        .whitespace_nowrap()
        .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
        .child(div().flex_1().min_w_0().overflow_hidden().text_ellipsis().child(head.join(" ")))
        .child(div().flex_none().child(last.clone()));
    let label = text!(strings, Localizable, "Restore code, partly hidden").into_owned().into();
    div()
        .flex_1()
        .min_w_0()
        .child(labelled_image("restore-code-masked", label, drawing, cx))
        .into_any_element()
}
