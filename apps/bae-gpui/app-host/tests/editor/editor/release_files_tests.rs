//! The release editor's Files list: the rows it builds, and the second player's button on a
//! skipped folder's audio file.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, strings::Strings, theme::GpuiTheme, BridgeFileAudition,
    BridgeMappingFile, BridgeMappingFileRow, BridgeMappingRole, BridgePreviewTarget,
    RecordingBugReporter,
};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::FakeReleaseEditSnapshot;
use bae_gpui_release_editing::{
    AuditionActions, GpuiReleaseFiles, ReleaseFileList, SheetCaptionActions, SheetLineSource,
};
use bae_gpui_work_budgets::WorkBudget;
use gpui::{
    div, point, px, Context, Entity, InteractiveElement, IntoElement, ParentElement, Pixels,
    Render, StatefulInteractiveElement, Styled, TestAppContext, Window,
};

use super::{
    host::{opening, EditorHost, PartSetup},
    release_editor_interaction_tests_pressing::field_values,
};
use crate::component_window::ComponentWindow;

/// What the list's actions ran, in order.
type Calls = Rc<RefCell<Vec<String>>>;

/// The Files list in a scroll of its own height and a width the test sets.
struct Files {
    list: ReleaseFileList,
    stack: Entity<Presentations>,
    strings: Entity<Strings>,
    theme: GpuiTheme,
    width: Pixels,
    calls: Calls,
}

impl Files {
    fn new(
        setup: PartSetup,
        cx: &mut Context<Self>,
        list: impl FnOnce(&FakeReleaseEditSnapshot, &Calls) -> ReleaseFileList,
    ) -> Self {
        let PartSetup { form, stack, strings, theme, .. } = setup;
        let theme = theme.read(cx).theme();
        let calls = Calls::default();
        let list = list(form.snapshot(), &calls);
        Self { list, stack, strings, theme, width: px(520.), calls }
    }

    fn release(setup: PartSetup, _: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::new(setup, cx, |form, _| {
            let rows = form.files.clone().expect("the form has a Files read");
            let sheets = SheetCaptionActions {
                open: Rc::new(|name, _, _, _| panic!("no test opens {name}")),
                place: Rc::new(|_, _, _, _| panic!("the list has no sheet")),
                bind: Rc::new(|_, _, _, _, _| panic!("the list has no sheet")),
                choices: SheetLineSource::Listed(BugReports::new(Arc::new(
                    RecordingBugReporter::default(),
                ))),
            };
            ReleaseFileList::Release { rows: rows.into(), sheets }
        })
    }

    fn skipped_folder(setup: PartSetup, _: &mut Window, cx: &mut Context<Self>) -> Self {
        Self::new(setup, cx, |form, calls| skipped(files_of(form), calls))
    }
}

fn files_of(form: &FakeReleaseEditSnapshot) -> Vec<BridgeMappingFile> {
    let rows = form.files.as_ref().expect("the form has a Files read").iter();
    rows.map(|row| match row {
        BridgeMappingFileRow::File { file } => file.clone(),
        BridgeMappingFileRow::Sheet { sheet } => panic!("{} is no file", sheet.name),
    })
    .collect()
}

fn skipped(files: Vec<BridgeMappingFile>, calls: &Calls) -> ReleaseFileList {
    let (previews, stops) = (calls.clone(), calls.clone());
    ReleaseFileList::SkippedFolder {
        files: files.into(),
        open: Rc::new(|name, _, _, _| panic!("no test opens {name}")),
        audition: AuditionActions {
            preview: Rc::new(move |target, _| {
                previews.borrow_mut().push(format!("preview {}", target.name))
            }),
            stop_preview: Rc::new(move |_| stops.borrow_mut().push("stop".into())),
        },
    }
}

impl Render for Files {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let files = GpuiReleaseFiles {
            list: self.list.clone(),
            stack: self.stack.clone(),
            strings: self.strings.clone(),
            theme: self.theme,
            enabled: true,
        };
        div().id("files").w(self.width).h(px(400.)).overflow_y_scroll().child(files)
    }
}

fn file(id: &str, role: BridgeMappingRole) -> BridgeMappingFile {
    BridgeMappingFile { file_id: id.into(), name: id.into(), size: 4_000, audition: None, role }
}

async fn open(
    files: Vec<BridgeMappingFile>,
    build: fn(PartSetup, &mut Window, &mut Context<Files>) -> Files,
) -> ComponentWindow<EditorHost<Files>> {
    let mut snapshot = opening();
    let rows = files.into_iter().map(|file| BridgeMappingFileRow::File { file });
    snapshot.files = Some(rows.collect());
    let change = |_: &mut FakeReleaseEditSnapshot,
                  change: &bae_gpui_bae_kit_services::ReleaseFormChange| {
        panic!("the Files list changes nothing, not {change:?}")
    };
    EditorHost::open(snapshot, change, build, |_, _, _, _| {}).await
}

/// Whether the window built the row whose id is `id`.
fn built(fixture: &mut ComponentWindow<EditorHost<Files>>, id: &'static str) -> bool {
    fixture.input.visual.debug_bounds(id).is_some()
}

mod a_long_list_of_files_builds_the_rows_near_the_viewport {
    use super::*;

    /// Opens 500 files in a list `width` points wide, then scrolls it to its end.
    async fn check(width: Pixels) {
        let files = (0..500)
            .map(|row| file(&format!("file-{row:03}.log"), BridgeMappingRole::Document))
            .collect();
        let mut fixture = open(files, Files::release).await;
        fixture.update("Give the list its width", move |host, _, cx| {
            host.part.update(cx, |part, cx| {
                part.width = width;
                cx.notify();
            })
        });
        assert!(built(&mut fixture, "release-file-file-000.log"));
        assert!(built(&mut fixture, "release-file-file-009.log"));
        assert!(!built(&mut fixture, "release-file-file-030.log"));
        assert!(!built(&mut fixture, "release-file-file-499.log"));

        fixture.counted(WorkBudget::discrete("Scroll to the end"), |window| {
            window.wheel(point(px(100.), px(200.)), point(0., -10_000.))
        });
        assert!(built(&mut fixture, "release-file-file-499.log"));
        assert!(!built(&mut fixture, "release-file-file-000.log"));
        fixture.finish();
    }

    #[gpui::test]
    async fn wide(_cx: &mut TestAppContext) {
        check(px(520.)).await;
    }

    #[gpui::test]
    async fn narrow(_cx: &mut TestAppContext) {
        check(px(260.)).await;
    }
}

/// A skipped folder's audio row has a Play button, which no document row has, so it takes its
/// own height and the rows after it start where it ends.
#[gpui::test]
async fn a_row_with_a_play_button_keeps_its_own_height(_cx: &mut TestAppContext) {
    let target = BridgePreviewTarget {
        path: b"d.flac".to_vec(),
        name: "d.flac".into(),
        start_sample: 0,
        end_sample: None,
    };
    let mut audio = file("d.flac", BridgeMappingRole::Audio);
    audio.audition = Some(BridgeFileAudition { target, previewing: false });
    let document = |id| file(id, BridgeMappingRole::Document);
    let files =
        vec![document("a.log"), document("b.log"), document("c.log"), audio, document("e.log")];
    let mut fixture = open(files, Files::skipped_folder).await;
    // The button's box is 15.5 px, which a window at one pixel per point rounds to the 15 px of a
    // document's line.
    fixture.input.scale(2.);
    fixture.app.settle().unwrap();
    let mut top = |id| fixture.input.visual.debug_bounds(id).expect("the row is built").top();
    let (b, c, e) =
        (top("release-file-b.log"), top("release-file-c.log"), top("release-file-e.log"));
    // From c to e are a document's row and the audio's, which is the taller.
    assert!(e - c > (c - b) * 2., "documents at {b:?}, {c:?} and {e:?}");
    fixture.finish();
}

mod the_button_reads_the_damage_and_the_size {
    use super::*;

    /// A document's row is a button named by the file, which also shows the file's size.
    #[gpui::test]
    async fn undamaged(_cx: &mut TestAppContext) {
        let files = vec![file("a.log", BridgeMappingRole::Document)];
        let mut fixture = open(files, Files::skipped_folder).await;
        fixture.input.activate_accessibility();
        fixture.app.settle().unwrap();
        let row = fixture.input.accessible_node("Button", "a.log");
        assert_eq!(row["aria"]["description"], "4 KB", "{row}");
        fixture.finish();
    }

    /// A damaged picture's row opens nothing, so a screen reader reads its texts, which say why the
    /// file is damaged and its size.
    #[gpui::test]
    async fn damaged(_cx: &mut TestAppContext) {
        let mut scan = file("scan.png", BridgeMappingRole::DamagedImage);
        scan.size = 6_000;
        let mut fixture = open(vec![scan], Files::skipped_folder).await;
        let texts = field_values(&mut fixture);
        assert_eq!(texts, ["Files", "scan.png", "Damaged image, not used as artwork", "6 KB"]);
        let read = fixture.input.read_in_order();
        assert!(!read.iter().any(|node| node["aria"]["role"] == "Button"), "{read:?}");
        fixture.finish();
    }
}

#[gpui::test]
async fn plays_and_stops_a_folder_file(_cx: &mut TestAppContext) {
    let target = BridgePreviewTarget {
        path: b"01 Northbound.flac".to_vec(),
        name: "01 Northbound.flac".into(),
        start_sample: 0,
        end_sample: None,
    };
    let mut audio = file("01 Northbound.flac", BridgeMappingRole::Audio);
    audio.audition = Some(BridgeFileAudition { target, previewing: false });
    let mut fixture = open(vec![audio], Files::skipped_folder).await;
    let button = "release-file-01 Northbound.flac-audition";

    fixture.counted(WorkBudget::discrete("Play the file"), |window| window.click(button));
    let played = |fixture: &ComponentWindow<EditorHost<Files>>| {
        let view = fixture.window;
        fixture.app.cx.read(|cx| view.read(cx).unwrap().part.read(cx).calls.borrow().clone())
    };
    assert_eq!(played(&fixture), ["preview 01 Northbound.flac"]);

    // The player holds the file, so the folder's next read shows it playing.
    fixture.update("Show it playing", |host, _, cx| {
        host.part.update(cx, |part, cx| {
            let ReleaseFileList::SkippedFolder { files, .. } = &part.list else {
                panic!("the list is a skipped folder's");
            };
            let mut files = files.to_vec();
            files[0].audition.as_mut().expect("the file plays").previewing = true;
            part.list = skipped(files, &part.calls);
            cx.notify();
        })
    });
    fixture.counted(WorkBudget::discrete("Stop the file"), |window| window.click(button));
    assert_eq!(played(&fixture), ["preview 01 Northbound.flac", "stop"]);
    fixture.finish();
}
