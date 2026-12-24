use std::rc::Rc;

use bae_gpui_bae_kit::{
    bridge_words::StatusTone,
    theme::{GpuiThemeColor, ThemeSpace},
};
use bae_gpui_bae_kit_views::{
    control::Control, GpuiNotice, NoticeAction, NoticeButtons, NoticeCentered, NoticeDetails,
    NoticeDismiss, NoticeHeading, NoticeLook, NoticeOpening, NoticeRow,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{div, AnyElement, App, ParentElement, Styled};

use crate::scenes::{component, preview, ComponentDraw};

const UNREACHABLE: &str = "Could not reach the cloud.";
const LONG: &str = "Could not reach the cloud. Your changes stay on this device and go up once it \
                    is back; nothing is lost in the meantime.";
const CLOSE_FAILED: &str = "Could not close the library";

/// What one row of the notice's preview shows.
#[derive(Clone, Copy)]
struct Shown {
    tone: StatusTone,
    look: Look,
    title: &'static str,
    advice: Option<&'static str>,
    action: Option<&'static str>,
    /// The centred notice's button that leaves its screen.
    leave: Option<&'static str>,
    details: Option<NoticeOpening>,
    below: bool,
    dismiss: bool,
}

/// The notice's looks, as the preview names them.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    Filled,
    Quiet,
    Centered,
    CenteredOnStage,
}

const PLAIN: Shown = Shown {
    tone: StatusTone::Neutral,
    look: Look::Filled,
    title: "",
    advice: None,
    action: None,
    leave: None,
    details: None,
    below: false,
    dismiss: false,
};

pub(super) const SCENES: [Scene<ComponentDraw>; 18] = [
    component("gpui.component.notice.neutral", |_, cx| {
        draw(Shown { title: "This library has no albums yet.", ..PLAIN }, cx)
    }),
    component("gpui.component.notice.info", |_, cx| {
        draw(
            Shown {
                tone: StatusTone::Info,
                title: "A newer version of this release is on Discogs.",
                ..PLAIN
            },
            cx,
        )
    }),
    component("gpui.component.notice.success", |_, cx| {
        draw(Shown { tone: StatusTone::Success, title: "Cloud connected.", ..PLAIN }, cx)
    }),
    component("gpui.component.notice.warning", |_, cx| {
        draw(Shown { tone: StatusTone::Warning, title: "Unsent changes will be lost", ..PLAIN }, cx)
    }),
    component("gpui.component.notice.warning-title-and-subtitle", |_, cx| {
        draw(
            Shown {
                tone: StatusTone::Warning,
                title: "Key not checked",
                advice: Some("Your key is saved."),
                ..PLAIN
            },
            cx,
        )
    }),
    component("gpui.component.notice.warning-title-subtitle-and-action", |_, cx| {
        draw(
            Shown {
                tone: StatusTone::Warning,
                title: "Key not checked",
                advice: Some("Your key is saved."),
                action: Some("Check now"),
                ..PLAIN
            },
            cx,
        )
    }),
    component("gpui.component.notice.danger", |_, cx| {
        draw(Shown { tone: StatusTone::Danger, title: UNREACHABLE, ..PLAIN }, cx)
    }),
    component("gpui.component.notice.danger-retry", |_, cx| {
        draw(
            Shown { tone: StatusTone::Danger, title: UNREACHABLE, action: Some("Retry"), ..PLAIN },
            cx,
        )
    }),
    component("gpui.component.notice.danger-details-and-retry", |_, cx| {
        draw(
            Shown {
                tone: StatusTone::Danger,
                title: UNREACHABLE,
                action: Some("Retry"),
                details: Some(NoticeOpening::Button),
                ..PLAIN
            },
            cx,
        )
    }),
    component("gpui.component.notice.danger-actions-below-long-text", |_, cx| {
        draw(
            Shown {
                tone: StatusTone::Danger,
                title: LONG,
                action: Some("Retry"),
                details: Some(NoticeOpening::Button),
                below: true,
                ..PLAIN
            },
            cx,
        )
    }),
    component("gpui.component.notice.danger-title-and-subtitle", |_, cx| {
        draw(
            Shown {
                tone: StatusTone::Danger,
                title: "bae could not open your library",
                advice: Some("Check your connection, then quit and reopen bae."),
                ..PLAIN
            },
            cx,
        )
    }),
    component("gpui.component.notice.warning-quiet-actions-below", |_, cx| {
        draw(
            Shown {
                tone: StatusTone::Warning,
                look: Look::Quiet,
                title: "Dropbox signed this device out.",
                action: Some("Open Sync Settings"),
                below: true,
                dismiss: true,
                ..PLAIN
            },
            cx,
        )
    }),
    component("gpui.component.notice.danger-quiet-with", |_, cx| {
        draw(
            Shown {
                tone: StatusTone::Danger,
                look: Look::Quiet,
                title: CLOSE_FAILED,
                dismiss: true,
                ..PLAIN
            },
            cx,
        )
    }),
    component("gpui.component.notice.danger-quiet-opens-its-details", |_, cx| {
        draw(
            Shown {
                tone: StatusTone::Danger,
                look: Look::Quiet,
                title: CLOSE_FAILED,
                details: Some(NoticeOpening::Row),
                dismiss: true,
                ..PLAIN
            },
            cx,
        )
    }),
    component("gpui.component.notice.danger-centred-a-failed-view", |_, cx| {
        draw(
            Shown {
                tone: StatusTone::Danger,
                look: Look::Centered,
                title: "Could not read your library",
                action: Some("Retry"),
                details: Some(NoticeOpening::Button),
                ..PLAIN
            },
            cx,
        )
    }),
    component("gpui.component.notice.danger-centred-with-a-subtitle", |_, cx| {
        draw(
            Shown {
                tone: StatusTone::Danger,
                look: Look::Centered,
                title: "Could not read your library",
                advice: Some("Signed out of Dropbox"),
                action: Some("Retry"),
                details: Some(NoticeOpening::Button),
                ..PLAIN
            },
            cx,
        )
    }),
    component("gpui.component.notice.danger-centred-with-cancel", |_, cx| {
        draw(
            Shown {
                tone: StatusTone::Danger,
                look: Look::Centered,
                title: "Could not read your library",
                action: Some("Retry"),
                leave: Some("Cancel"),
                details: Some(NoticeOpening::Button),
                ..PLAIN
            },
            cx,
        )
    }),
    component("gpui.component.notice.stage", |_, cx| {
        draw(
            Shown {
                tone: StatusTone::Danger,
                look: Look::CenteredOnStage,
                title: "Could not read your library",
                action: Some("Retry"),
                details: Some(NoticeOpening::Button),
                ..PLAIN
            },
            cx,
        )
    }),
];

fn draw(shown: Shown, cx: &App) -> AnyElement {
    let look = BaeShotLook::COMPONENT;
    let theme = look.theme();
    let heading = match shown.advice {
        Some(advice) => NoticeHeading::Titled {
            title: shown.title.into(),
            advice: Some(advice.into()),
            listed: Vec::new(),
        },
        None => NoticeHeading::Line(shown.title.into()),
    };
    let row = NoticeRow {
        buttons: if shown.below { NoticeButtons::Below } else { NoticeButtons::Inline },
        dismiss: shown
            .dismiss
            .then(|| NoticeDismiss { focus: cx.focus_handle(), press: Rc::new(|_, _| ()) }),
    };
    let button = |id: &'static str, label: &'static str| {
        NoticeAction::new(Control::new(id, label, &cx.focus_handle()), |_, _| ())
    };
    let centered = NoticeCentered { leave: shown.leave.map(|label| button("notice-leave", label)) };
    let notice_look = match shown.look {
        Look::Filled => NoticeLook::Filled(row),
        Look::Quiet => NoticeLook::Quiet(row),
        Look::Centered => NoticeLook::Centered(centered),
        Look::CenteredOnStage => NoticeLook::CenteredOnStage(centered),
    };
    let mut notice = GpuiNotice::new("notice", heading, shown.tone, notice_look);
    notice.action = shown.action.map(|label| button("notice-action", label));
    notice.details = shown.details.map(|opening| NoticeDetails {
        opening,
        focus: cx.focus_handle(),
        tab_stop: true,
        open: Rc::new(|_, _| ()),
    });
    let notice = notice.element(theme, &look.strings(), cx);
    // The stage look sits on the picture viewer's backdrop.
    if shown.look == Look::CenteredOnStage {
        preview(
            div()
                .w_full()
                .bg(theme.color(GpuiThemeColor::BACKDROP))
                .py(ThemeSpace::HAIRLINE)
                .child(notice),
        )
    } else {
        preview(div().w_full().child(notice))
    }
}
