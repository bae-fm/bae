use std::borrow::Cow;

use bae_gpui_bae_kit::{
    bridge_words::StatusTone, strings::Strings, text, BridgeOriginalProblem,
    BridgeUnavailableOriginals,
};
use bae_gpui_bae_kit_views::{
    control::Control, GpuiNotice, NoticeAction, NoticeButtons, NoticeHeading, NoticeLook,
    NoticeRow, WindowAction,
};
use gpui::{FocusHandle, SharedString};

/// What happened to a release's original files on the computer that keeps the library, and what
/// the person can do about it: a warning with *Show in file manager*, which shows the first of the
/// files, or the nearest folder above it that is there. Nothing uploads there, so it speaks of no
/// upload.
pub struct OriginalNotice<'a> {
    /// What the notice and its button are named by.
    pub id: &'static str,
    pub originals: &'a BridgeUnavailableOriginals,
    /// The focus of *Show in file manager*.
    pub focus: &'a FocusHandle,
    pub on_show: WindowAction,
}

impl OriginalNotice<'_> {
    /// The notice in `look`, which puts its button under its words.
    pub fn notice(self, look: fn(NoticeRow) -> NoticeLook, strings: &Strings) -> GpuiNotice {
        let heading = NoticeHeading::Titled {
            title: title(self.originals, strings).into_owned().into(),
            advice: Some(advice(self.originals, strings).into_owned().into()),
            listed: Vec::new(),
        };
        let mut notice = GpuiNotice::new(
            SharedString::from(format!("{}-notice", self.id)),
            heading,
            StatusTone::Warning,
            look(NoticeRow { buttons: NoticeButtons::Below, dismiss: None }),
        );
        let show = Control::new(
            SharedString::from(format!("{}-action", self.id)),
            text!(strings, Core, "ui.gpui.import.show_in_file_manager").into_owned(),
            self.focus,
        );
        let on_show = self.on_show;
        notice.action = Some(NoticeAction::new(show, move |window, cx| on_show(window, cx)));
        notice
    }
}

/// What happened: the file by name, or how many files have the problem.
fn title(originals: &BridgeUnavailableOriginals, strings: &Strings) -> Cow<'static, str> {
    let (name, count) = (originals.file_name.as_str(), i64::from(originals.files));
    match (originals.problem, count) {
        (BridgeOriginalProblem::Missing, 1) => text!(strings, Localizable, "%@ is missing", name),
        (BridgeOriginalProblem::Missing, _) => {
            text!(strings, Localizable, "%lld files are missing", count)
        }
        (BridgeOriginalProblem::Changed, 1) => text!(strings, Localizable, "%@ has changed", name),
        (BridgeOriginalProblem::Changed, _) => {
            text!(strings, Localizable, "%lld files have changed", count)
        }
        (BridgeOriginalProblem::PermissionDenied | BridgeOriginalProblem::Unreadable, 1) => {
            text!(strings, Localizable, "bae cannot open %@", name)
        }
        (BridgeOriginalProblem::PermissionDenied | BridgeOriginalProblem::Unreadable, _) => {
            text!(strings, Localizable, "bae cannot open %lld files", count)
        }
    }
}

/// What the person can do about it.
fn advice(originals: &BridgeUnavailableOriginals, strings: &Strings) -> Cow<'static, str> {
    match (originals.problem, originals.files) {
        (BridgeOriginalProblem::Missing, 1) => {
            text!(strings, Localizable, "Put it back in its folder, or connect the drive it is on.")
        }
        (BridgeOriginalProblem::Missing, _) => text!(
            strings,
            Localizable,
            "Put them back in their folder, or connect the drive they are on."
        ),
        (BridgeOriginalProblem::Changed, 1) => text!(
            strings,
            Localizable,
            "Put the original file back, or delete this release and import it again."
        ),
        (BridgeOriginalProblem::Changed, _) => text!(
            strings,
            Localizable,
            "Put the original files back, or delete this release and import it again."
        ),
        (BridgeOriginalProblem::PermissionDenied | BridgeOriginalProblem::Unreadable, 1) => text!(
            strings,
            Localizable,
            "Check that your account on this computer may read the file."
        ),
        (BridgeOriginalProblem::PermissionDenied | BridgeOriginalProblem::Unreadable, _) => text!(
            strings,
            Localizable,
            "Check that your account on this computer may read the files."
        ),
    }
}
