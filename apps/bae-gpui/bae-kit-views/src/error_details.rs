use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::DisplayError,
    strings::Strings,
    text_direction::TextDirection,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeRadius, ThemeSpace,
    },
};
use gpui::{
    div, px, App, Entity, FocusHandle, InteractiveElement, IntoElement, ParentElement, Pixels,
    Role, SharedString, StatefulInteractiveElement, Styled, WeakEntity,
};

use crate::{
    control::{help_tip, symbol, Control, OnReturn},
    shot_elements::shown_text,
    AlertAnswer, AlertButtonRole, AlertRequest, NoticeDetails, NoticeOpening, Pasteboard,
    Presentations, WindowAction,
};

const CAUSES_GROUP: &str = "alert-causes";

/// The causes as shown in the alert and the complete text for Copy details.
#[derive(Clone)]
pub struct GpuiErrorDetailsText {
    /// What Copy copies: the category's line and all of the causes.
    original: SharedString,
    /// What the alert shows: the category's line and the causes' excerpt.
    displayed: SharedString,
}

impl GpuiErrorDetailsText {
    pub fn from_failure(error: &DisplayError, notice_title: &str) -> Option<Self> {
        let category = (notice_title != error.line).then_some(error.line.as_str());
        // A person copies the category's line without the marks that set its direction, and the
        // causes as core gave them.
        let copied_category = category.map(TextDirection::without_isolates);
        let original = lines(copied_category.as_deref(), error.detail.as_deref())?.into();
        let displayed = lines(category, error.detail_excerpt().as_deref())?.into();
        Some(Self { original, displayed })
    }

    pub fn original(&self) -> &str {
        &self.original
    }

    pub fn displayed(&self) -> &str {
        &self.displayed
    }
}

/// The category's line above the causes, or the one of them there is.
fn lines(category: Option<&str>, causes: Option<&str>) -> Option<String> {
    match (category, causes) {
        (Some(category), Some(causes)) => Some(format!("{category}\n{causes}")),
        (category, causes) => category.or(causes).map(str::to_owned),
    }
}

pub struct GpuiErrorDetails {
    pub text: GpuiErrorDetailsText,
    pub copy_label: SharedString,
    pub copy_focus: FocusHandle,
    /// Copy is at the side the causes end at.
    pub direction: TextDirection,
}

impl GpuiErrorDetails {
    pub fn new(
        causes: SharedString,
        excerpt: Option<SharedString>,
        copy_label: SharedString,
        copy_focus: FocusHandle,
        direction: TextDirection,
    ) -> Self {
        let displayed = excerpt.unwrap_or_else(|| causes.clone());
        let text = GpuiErrorDetailsText { original: causes, displayed };
        Self { text, copy_label, copy_focus, direction }
    }

    /// The height of the box of causes and the margin above it, with one line of causes.
    pub(super) fn least_height() -> Pixels {
        let line = GpuiThemeTextStyle::MONO.line_height.expect("monospaced text has a line height");
        ThemeSpace::LINE + ThemeSpace::RELATED * 2. + line
    }

    pub fn element(self, theme: GpuiTheme, bundled_fonts: bool, cx: &App) -> impl IntoElement {
        let excerpt = keep_line_endings_together(self.text.displayed());
        let copy = Control::new("alert-copy", self.copy_label, &self.copy_focus);
        let side = GpuiThemeIcon::SMALL.symbol_size();
        let button = copy
            .element(
                div()
                    .size(side)
                    .opacity(0.)
                    .group_hover(CAUSES_GROUP, |button| button.opacity(1.))
                    .child(symbol(
                        "content_copy.svg",
                        side,
                        theme.color(GpuiThemeColor::TEXT_SECONDARY),
                    )),
                Role::Button,
                theme,
            )
            .focus(|button| button.opacity(1.))
            .tooltip(help_tip(copy.label.clone(), theme));
        let button = copy.pressed_button(
            button,
            OnReturn::PassOn,
            move |_, cx| Pasteboard::copy(self.text.original(), cx),
            cx,
        );
        let causes = div()
            .id(CAUSES_GROUP)
            .debug_selector(|| CAUSES_GROUP.into())
            .group(CAUSES_GROUP)
            .rounded(ThemeRadius::FIELD)
            .bg(theme.surfaces().background)
            .relative()
            .mt(ThemeSpace::LINE)
            .min_h_0()
            .flex()
            .flex_col()
            .py(ThemeSpace::RELATED)
            .child(
                GpuiThemeTextStyle::MONO
                    .styled_div(bundled_fonts)
                    .id("alert-cause-text")
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .min_w_0()
                    .min_h_0()
                    .max_h(px(108.))
                    .overflow_y_scroll()
                    .child(shown_text(excerpt, cx)),
            )
            .child(
                self.direction
                    .inset_trailing(div().absolute().top(ThemeSpace::RELATED), ThemeSpace::RELATED)
                    .child(button),
            );
        // The causes keep the room that Copy takes.
        self.direction.pad(
            causes,
            ThemeSpace::RELATED + ThemeSpace::LINE,
            ThemeSpace::SECTION + ThemeSpace::COMPACT,
        )
    }
}

/// The alert a failure's Details opens in its window's stack: the title the
/// failure was shown under, what to do about it, the causes and OK. The causes
/// are [`GpuiErrorDetailsText::from_failure`]'s for that title.
pub fn error_details_alert(
    details: GpuiErrorDetailsText,
    title: SharedString,
    advice: Option<SharedString>,
    strings: &Strings,
) -> AlertRequest {
    let ok = AlertAnswer::ok(AlertButtonRole::Action, Rc::new(|_, _| ()), strings);
    AlertRequest {
        title,
        message: advice,
        details: Some(details),
        suppression: None,
        first_answer: ok,
        other_answers: Vec::new(),
        // The notice it opened from goes on stating the failure.
        states_failure: false,
    }
}

impl NoticeDetails {
    /// The Details button of a notice headed by `error`'s line, when the failure
    /// has causes: a press opens them in an alert of `stack`. The notice is in
    /// that stack, so it holds the stack weakly.
    pub fn alert(
        stack: WeakEntity<Presentations>,
        strings: Entity<Strings>,
        focus: FocusHandle,
        error: &DisplayError,
    ) -> Option<Self> {
        Self::alert_titled(stack, strings, focus, error, error.line.clone().into())
    }

    /// [`Self::alert`] for a notice headed by `title`, which the alert takes too.
    pub fn alert_titled(
        stack: WeakEntity<Presentations>,
        strings: Entity<Strings>,
        focus: FocusHandle,
        error: &DisplayError,
        title: SharedString,
    ) -> Option<Self> {
        // A failure with no causes says all it has in its line.
        let open = error_details_opener(error, title, None, stack, &strings)?;
        Some(Self { opening: NoticeOpening::Button, focus, tab_stop: true, open })
    }
}

/// What a failure's Details does: open [`error_details_alert`] in `stack` with the causes of the
/// failure that `title` and `advice` tell of. None for a failure with no causes.
pub fn error_details_opener(
    shown: &DisplayError,
    title: SharedString,
    advice: Option<SharedString>,
    stack: WeakEntity<Presentations>,
    strings: &Entity<Strings>,
) -> Option<WindowAction> {
    // The causes leave out a line the alert already says.
    let said = advice.as_ref().filter(|advice| advice.as_ref() == shown.line).unwrap_or(&title);
    let causes = GpuiErrorDetailsText::from_failure(shown, said)?;
    let strings = strings.clone();
    Some(Rc::new(move |window, cx| {
        let ask =
            error_details_alert(causes.clone(), title.clone(), advice.clone(), strings.read(cx));
        // A released stack's window is gone, with what opened from it.
        stack.update_unless_released(cx, |stack, cx| {
            stack.open_alert(ask, window, cx);
        });
    }))
}

/// Keep the last two words of each line together.
pub(super) fn keep_line_endings_together(text: &str) -> String {
    text.split('\n')
        .map(|line| {
            let end = line.trim_end_matches([' ', '\t']).len();
            let Some(space) = line[..end].rfind(' ') else { return line.to_owned() };
            if !line[..space].ends_with(|ch: char| !ch.is_whitespace()) {
                return line.to_owned();
            }
            format!("{}\u{a0}{}", &line[..space], &line[space + 1..])
        })
        .collect::<Vec<_>>()
        .join("\n")
}
