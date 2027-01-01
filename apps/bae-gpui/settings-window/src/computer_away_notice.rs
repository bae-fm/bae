use bae_gpui_bae_kit::{bridge_words::StatusTone, strings::Strings, text, theme::GpuiTheme};
use bae_gpui_bae_kit_views::{GpuiNotice, NoticeHeading, NoticeLook};
use gpui::{AnyElement, App};

/// Under the code for a new device or person, while `computer`, which keeps the library, does not
/// answer: the code is good, and works once the computer does.
pub(crate) fn computer_away_notice(
    computer: &str,
    theme: GpuiTheme,
    strings: &Strings,
    cx: &App,
) -> AnyElement {
    let title = text!(strings, Localizable, "%@ does not answer", computer);
    let advice = text!(strings, Localizable, "The new device cannot connect until it does.");
    let heading = NoticeHeading::Titled {
        title: title.into_owned().into(),
        advice: Some(advice.into_owned().into()),
        listed: Vec::new(),
    };
    let look = NoticeLook::Quiet(Default::default());
    GpuiNotice::new("computer-away", heading, StatusTone::Warning, look).element(theme, strings, cx)
}
