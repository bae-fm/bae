use bae_gpui_bae_kit::{bridge_words::StatusTone, strings::Strings, text, theme::GpuiTheme};
use bae_gpui_bae_kit_views::{GpuiNotice, NoticeHeading, NoticeLook};
use gpui::{AnyElement, App};

/// Says that the computer that keeps the code's library does not answer, and, when the setup
/// `keeps_trying`, that it goes on by itself once the computer does.
pub(crate) fn unreached_notice(
    keeps_trying: bool,
    theme: GpuiTheme,
    strings: &Strings,
    cx: &App,
) -> AnyElement {
    let title = text!(strings, Localizable, "The computer that keeps this library does not answer");
    let check = text!(
        strings,
        Localizable,
        "Check that it is awake and that the library is open there in bae."
    );
    let advice = if keeps_trying {
        format!("{check} {}", text!(strings, Localizable, "bae keeps trying."))
    } else {
        check.into_owned()
    };
    let heading = NoticeHeading::Titled {
        title: title.into_owned().into(),
        advice: Some(advice.into()),
        listed: Vec::new(),
    };
    let look = NoticeLook::Quiet(Default::default());
    GpuiNotice::new("computer-unreached", heading, StatusTone::Warning, look)
        .element(theme, strings, cx)
}
