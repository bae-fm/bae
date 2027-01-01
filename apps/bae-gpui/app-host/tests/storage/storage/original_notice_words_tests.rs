//! What the computer that keeps the library says of original files that it cannot read.

use std::rc::Rc;

use bae_gpui_bae_kit::{BridgeOriginalProblem, BridgeUnavailableOriginals};
use bae_gpui_bae_kit_views::{NoticeHeading, NoticeLook};
use bae_gpui_storage_manager::OriginalNotice;
use bae_gpui_test_support::for_each_case;
use gpui::TestAppContext;

use crate::test_strings::english;

/// The title and the advice of the notice for `files` originals with `problem`.
fn notice(problem: BridgeOriginalProblem, files: u32, cx: &mut TestAppContext) -> [String; 2] {
    let file_name = "01 Harbor Lights.flac".into();
    let originals = BridgeUnavailableOriginals { problem, file_name, files };
    let focus = cx.update(|cx| cx.focus_handle());
    let notice = OriginalNotice {
        id: "original",
        originals: &originals,
        focus: &focus,
        on_show: Rc::new(|_, _| ()),
    };
    let NoticeHeading::Titled { title, advice, .. } =
        notice.notice(NoticeLook::Quiet, &english()).heading
    else {
        panic!("the notice has a title");
    };
    [title.to_string(), advice.expect("the notice says what to do").to_string()]
}

fn one_file((problem, title): (BridgeOriginalProblem, &str), cx: &mut TestAppContext) {
    assert_eq!(notice(problem, 1, cx)[0], title);
}

for_each_case!(gpui one_file:
    missing => (BridgeOriginalProblem::Missing, "01 Harbor Lights.flac is missing"),
    changed => (BridgeOriginalProblem::Changed, "01 Harbor Lights.flac has changed"),
    permission_denied => {
        (BridgeOriginalProblem::PermissionDenied, "bae cannot open 01 Harbor Lights.flac")
    },
    unreadable => (BridgeOriginalProblem::Unreadable, "bae cannot open 01 Harbor Lights.flac"),
);

#[gpui::test]
fn several_files(cx: &mut TestAppContext) {
    use BridgeOriginalProblem::{Changed, Missing, Unreadable};
    assert_eq!(
        notice(Missing, 3, cx),
        ["3 files are missing", "Put them back in their folder, or connect the drive they are on.",]
    );
    assert_eq!(notice(Changed, 3, cx)[0], "3 files have changed");
    assert_eq!(notice(Unreadable, 3, cx)[0], "bae cannot open 3 files");
}
