use std::{borrow::Cow, rc::Rc};

use bae_gpui_bae_kit::{
    bridge_words::{DisplayError, LocalizedFailure, StatusTone},
    strings::Strings,
    text,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeTextStyle, GpuiWindowTheme, ThemeRadius, ThemeSpace,
    },
    BridgeRestoreCodeShare, BridgeStorageLocation,
};
use bae_gpui_bae_kit_services::{RestoreCodeReveal, RestoreCodeState};
use bae_gpui_bae_kit_views::{
    control::Control, shot_elements::labelled_image, ButtonAction, ButtonKind, ButtonSize,
    ButtonTone, GpuiButton, GpuiNotice, GpuiSection, GpuiSpinner, NoticeDetails, NoticeHeading,
    NoticeLook, NoticeOpening, Pasteboard,
};
use gpui::{
    div, prelude::FluentBuilder, AnyElement, App, Context, Entity, FocusHandle, IntoElement,
    LayoutDirection, ParentElement, Render, SharedString, Styled, Window,
};

use crate::{GpuiNote, SelectableText};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;

type PrintCode = Rc<dyn Fn(&str, &mut Window, &mut App)>;
type OpenFailure = Rc<dyn Fn(&DisplayError, &mut Window, &mut App)>;

/// The person's restore code in Settings: masked until they show it, with Copy
/// and Print. The screen that shows the view owns `reveal`, opens it with the
/// screen and closes it when the screen goes away.
pub struct GpuiRestoreCode {
    reveal: Entity<RestoreCodeReveal>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    /// The screen's heading over the section.
    pub title: Option<SharedString>,
    /// Where the library is stored, which the notes under the code go by.
    pub location: Option<BridgeStorageLocation>,
    /// Prints the code, given in groups of four.
    print: PrintCode,
    /// Opens the causes of a failure.
    open_details: OpenFailure,
    /// Whether the person copied this code, which the Copy button says.
    copied: bool,
    details_focus: FocusHandle,
    show_focus: FocusHandle,
    print_focus: FocusHandle,
    copy_focus: FocusHandle,
}

/// What a press on the code's row needs.
struct CodeRow {
    share: BridgeRestoreCodeShare,
    shown: bool,
}

impl GpuiRestoreCode {
    pub fn new(
        reveal: Entity<RestoreCodeReveal>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        print: impl Fn(&str, &mut Window, &mut App) + 'static,
        open_details: impl Fn(&DisplayError, &mut Window, &mut App) + 'static,
        cx: &mut Context<Self>,
    ) -> Self {
        cx.observe(&strings, |_, _, cx| cx.notify()).detach();
        cx.observe(&theme, |_, _, cx| cx.notify()).detach();
        cx.observe(&reveal, |code, reveal, cx| {
            let holds_code = matches!(
                reveal.read(cx).state(),
                RestoreCodeState::Masked(_) | RestoreCodeState::Shown(_)
            );
            code.copied &= holds_code;
            cx.notify();
        })
        .detach();
        Self {
            reveal,
            strings,
            theme,
            title: None,
            location: None,
            print: Rc::new(print),
            open_details: Rc::new(open_details),
            copied: false,
            details_focus: cx.focus_handle(),
            show_focus: cx.focus_handle(),
            print_focus: cx.focus_handle(),
            copy_focus: cx.focus_handle(),
        }
    }

    fn failure(
        &self,
        error: &bae_gpui_bae_kit::BridgeError,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &App,
    ) -> AnyElement {
        let Some(error) = error.display_error(strings) else {
            unreachable!("a cancelled generation closes the reveal");
        };
        let details = error.detail.is_some().then(|| {
            let open = self.open_details.clone();
            let failure = error.clone();
            NoticeDetails {
                opening: NoticeOpening::Button,
                focus: self.details_focus.clone(),
                tab_stop: true,
                open: Rc::new(move |window, cx| open(&failure, window, cx)),
            }
        });
        let mut notice = GpuiNotice::new(
            "restore-code-failure",
            NoticeHeading::Line(error.line.into()),
            StatusTone::Danger,
            NoticeLook::Quiet(Default::default()),
        );
        notice.details = details;
        notice.element(theme, strings, cx)
    }

    /// What the code is for. A library that a computer keeps is lost with that computer, and no
    /// code brings it back.
    fn code_use(&self, strings: &Strings) -> Cow<'static, str> {
        match &self.location {
            Some(BridgeStorageLocation::OwnComputer { computer: None }) => {
                text!(strings, Core, "ui.gpui.restore_code.kept_here")
            }
            Some(BridgeStorageLocation::OwnComputer { computer: Some(computer) }) => text!(
                strings,
                Localizable,
                "Print this code or save it in a password manager. It adds a new device while %@ keeps this library. It cannot bring the library back if you lose %@.",
                computer,
                computer
            ),
            _ => text!(
                strings,
                Localizable,
                "Print this code or save it in a password manager. It gets you back into your library if you lose all your devices."
            ),
        }
    }

    fn code_row(
        &self,
        row: CodeRow,
        theme: GpuiTheme,
        strings: &Strings,
        cx: &Context<Self>,
    ) -> AnyElement {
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
        let toggle =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("restore-code-show", toggle_label.into_owned(), &self.show_focus),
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
        let print =
            GpuiButton::new(ButtonKind::Secondary, ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new(
                        "restore-code-print",
                        text!(strings, Localizable, "Print…").into_owned(),
                        &self.print_focus,
                    ),
                    theme,
                    ButtonAction::Press,
                    move |window, cx| print(&printed, window, cx),
                    cx,
                );
        let (icon, copy_label) = if self.copied {
            ("check.svg", text!(strings, Localizable, "Copied"))
        } else {
            ("content_copy.svg", text!(strings, Localizable, "Copy"))
        };
        let full_code = row.share.code;
        let entity = cx.entity();
        let copy =
            GpuiButton::new(ButtonKind::Icon(icon), ButtonSize::Regular, ButtonTone::Inherited)
                .element(
                    Control::new("restore-code-copy", copy_label.into_owned(), &self.copy_focus),
                    theme,
                    ButtonAction::Press,
                    move |_, cx| {
                        Pasteboard::copy(&full_code, cx);
                        entity.update(cx, |code, cx| {
                            code.copied = true;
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

impl Render for GpuiRestoreCode {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let strings_entity = self.strings.clone();
        let strings = strings_entity.read(cx);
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
            RestoreCodeState::Failed(error) => self.failure(error, theme, strings, cx),
        };
        let has_code = row.is_some();
        let content = match row {
            Some(row) => self.code_row(row, theme, strings, cx),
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
                    .child(note(self.code_use(strings)))
                    // The code does not carry the access key that opens an S3 library.
                    .children(matches!(self.location, Some(BridgeStorageLocation::S3 { .. })).then(
                        || {
                            note(text!(
                                strings,
                                Localizable,
                                "You will also need your S3 access key and secret."
                            ))
                        },
                    ))
            })
            .into_any_element();
        // GPUI measures text unwrapped, so without a zero minimum the whole code
        // would set the section's width and push its buttons out of the window.
        GpuiSection { eyebrow: None, title: self.title.clone(), content, footer: None }
            .element(theme, cx)
            .w_full()
            .min_w_0()
    }
}

/// A picture of the code and not words to read out: the dots say nothing, and
/// the code stays hidden until the person shows it. The last group stays whole
/// when the row is too narrow for every group.
fn masked_code(groups: &[String], theme: GpuiTheme, strings: &Strings, cx: &App) -> AnyElement {
    let (last, head) = groups.split_last().expect("a restore code has groups");
    let drawing = div()
        .flex()
        // A code reads from left to right in each language, and its dots fill from the left.
        .layout_direction(LayoutDirection::LeftToRight)
        .text_align(TextDirection::LeftToRight.text_start())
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
