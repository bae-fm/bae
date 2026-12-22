use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::DisplayError,
    strings::Strings,
    text,
    theme::{
        GpuiTheme, GpuiThemeColor, GpuiThemeIcon, GpuiThemeTextStyle, ThemeRadius, ThemeSpace,
    },
};
use gpui::{
    div, px, App, FocusHandle, InteractiveElement, IntoElement, ParentElement, Role, SharedString,
    StatefulInteractiveElement, Styled,
};

use crate::{
    control::{help_tip, symbol, Control},
    shot_elements::{shot_button, shot_text, Role as ShotRole, Semantics},
    AlertAnswer, AlertButtonRole, AlertRequest, Pasteboard,
};

const CAUSES_GROUP: &str = "alert-causes";

/// The causes as shown in the alert and the complete text for Copy details.
#[derive(Clone)]
pub struct GpuiErrorDetailsText {
    original: SharedString,
    excerpt: Option<SharedString>,
}

impl GpuiErrorDetailsText {
    pub fn from_failure(error: &DisplayError, notice_title: &str) -> Option<Self> {
        let category = (notice_title != error.line).then_some(error.line.as_str());
        let original = match (category, &error.detail) {
            (Some(category), Some(detail)) => format!("{category}\n{detail}").into(),
            (Some(category), None) => category.to_owned().into(),
            (None, Some(detail)) => detail.clone().into(),
            (None, None) => return None,
        };
        let excerpt = error.detail_excerpt().map(|excerpt| match category {
            Some(category) => format!("{category}\n{excerpt}").into(),
            None => excerpt.into(),
        });
        Some(Self { original, excerpt })
    }

    pub fn original(&self) -> &str {
        &self.original
    }

    pub fn displayed(&self) -> &str {
        self.excerpt.as_ref().unwrap_or(&self.original)
    }
}

pub struct GpuiErrorDetails {
    pub text: GpuiErrorDetailsText,
    pub copy_label: SharedString,
    pub copy_focus: FocusHandle,
}

impl GpuiErrorDetails {
    pub fn new(
        causes: SharedString,
        excerpt: Option<SharedString>,
        copy_label: SharedString,
        copy_focus: FocusHandle,
    ) -> Self {
        Self { text: GpuiErrorDetailsText { original: causes, excerpt }, copy_label, copy_focus }
    }

    pub fn element(self, theme: GpuiTheme, bundled_fonts: bool, cx: &App) -> impl IntoElement {
        let excerpt = keep_line_endings_together(self.text.displayed());
        let copy = Control::new("alert-copy", self.copy_label, &self.copy_focus);
        let mut semantics = Semantics::new(ShotRole::Button, "Button");
        semantics.label = Some(copy.label.to_string());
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
        let button = shot_button(
            copy.action(button, false, move |_, cx| Pasteboard::copy(self.text.original(), cx)),
            semantics,
            &copy.focus,
            cx,
        );
        div()
            .id(CAUSES_GROUP)
            .debug_selector(|| CAUSES_GROUP.into())
            .group(CAUSES_GROUP)
            .rounded(ThemeRadius::FIELD)
            .bg(theme.surfaces().background)
            .relative()
            .mt(ThemeSpace::LINE)
            .py(ThemeSpace::RELATED)
            .pl(ThemeSpace::RELATED + ThemeSpace::LINE)
            .pr(ThemeSpace::SECTION + ThemeSpace::COMPACT)
            .child(
                GpuiThemeTextStyle::MONO
                    .styled_div(bundled_fonts)
                    .id("alert-cause-text")
                    .text_color(theme.color(GpuiThemeColor::TEXT_SECONDARY))
                    .min_w_0()
                    .max_h(px(108.))
                    .overflow_y_scroll()
                    .child(shot_text(excerpt, cx)),
            )
            .child(
                div().absolute().top(ThemeSpace::RELATED).right(ThemeSpace::RELATED).child(button),
            )
    }
}

/// The alert a failure's Details opens in its window's stack: the title the
/// failure was shown under, what to do about it, the causes and OK. Nothing
/// opens for a failure that `title` states whole: one with no detail, shown by
/// its own line.
pub fn error_details_alert(
    error: &DisplayError,
    title: SharedString,
    advice: Option<SharedString>,
    strings: &Strings,
) -> Option<AlertRequest> {
    let details = GpuiErrorDetailsText::from_failure(error, &title)?;
    let ok = AlertAnswer {
        label: text!(strings, Localizable, "OK").into_owned().into(),
        role: AlertButtonRole::Action,
        choose: Rc::new(|_, _| ()),
    };
    Some(AlertRequest {
        title,
        message: advice.unwrap_or_default(),
        details: Some(details),
        suppression: None,
        answers: vec![ok],
        // The notice it opened from goes on stating the failure.
        states_failure: false,
        scrim: true,
    })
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
