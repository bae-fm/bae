//! A library release's Files list and images in the release editor's window, with the document
//! viewer over them while the store holds a document.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, strings::Strings, theme::GpuiWindowTheme, BridgeCoverImageSource,
    BridgeCoverKey, BridgeError, BridgeGallerySource, BridgeMappingFile, BridgeMappingFileRow,
    BridgeMappingRole, BridgePictureFit, BridgeReleaseImage, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageStore};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, PresentationId, Presentations};
use bae_gpui_document_viewer::GpuiDocumentViewer;
use bae_gpui_fake_core::FakeImages;
use bae_gpui_release_editing::{
    GpuiImportImages, GpuiReleaseFiles, ImportImageList, ReleaseFileList, SheetCaptionActions,
    SheetLineSource,
};
use bae_gpui_services::{app_error_alert::AppErrorAlert, ui_store::UiStore};
use gpui::{
    div, App, AppContext, Context, Entity, InteractiveElement, IntoElement, ParentElement, Render,
    StatefulInteractiveElement, Styled, Window,
};

use super::host::{opening, EditorHost, PartSetup};
use crate::{component_window::ComponentWindow, pictures::png};

/// The text the fake core reads from each document.
pub(super) const DOCUMENT: &str = "The audio copy completed.";

pub(super) struct Documents {
    pub(super) ui: Entity<UiStore>,
    pub(super) alert: Entity<AppErrorAlert>,
    /// What the fake core answers each document read.
    pub(super) answer: Rc<RefCell<Result<String, BridgeError>>>,
    viewer: Option<PresentationId>,
    sheets: SheetCaptionActions,
    rows: Rc<[BridgeMappingFileRow]>,
    images: Option<(ImportImageList, ImageStore<FakeImages>)>,
    /// What each click on a picture named, in order.
    pub(super) opened_images: Rc<RefCell<Vec<BridgeCoverKey>>>,
    stack: Entity<Presentations>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
}

impl Documents {
    fn new(
        setup: PartSetup,
        pictures: &'static [&'static str],
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let PartSetup {
            form,
            line,
            stack,
            strings,
            theme,
            images: store,
            fake_images,
            unanswered,
            ..
        } = setup;
        let alert = cx.new(AppErrorAlert::new);
        // The window shows the store's errors, as a window with an `ErrorAlert` does.
        let window_id = window.window_handle().window_id();
        alert.update(cx, |alert, cx| alert.place_pending(window_id, cx));
        let ui = cx.new(|cx| UiStore::new(alert.clone(), cx));
        cx.observe_in(&ui, window, Self::follow_document).detach();
        let opened_images = Rc::new(RefCell::new(Vec::new()));
        let images = (!pictures.is_empty()).then(|| {
            // The window draws at one pixel per point once it is sized.
            let pixels = ImageStore::<FakeImages>::pixel_width(128., 1.);
            let rows: Vec<BridgeReleaseImage> = pictures.iter().map(|id| image(id)).collect();
            for row in &rows {
                let source = BridgeCoverImageSource::ReleaseImage {
                    release_id: "release".into(),
                    source: row.source.clone(),
                };
                fake_images.answer_image(
                    &ImageContent::from(source),
                    pixels,
                    BridgePictureFit::Cover,
                    Ok(Some(png())),
                );
            }
            let opened = opened_images.clone();
            let list = ImportImageList::Release {
                release_id: "release".into(),
                images: rows.into(),
                open: Rc::new(move |key, _, _| opened.borrow_mut().push(key)),
            };
            (list, store)
        });
        let (reads, ui_of_read, strings_of_read) = (line, ui.clone(), strings.clone());
        let answer = Rc::new(RefCell::new(Ok(DOCUMENT.to_owned())));
        let read_answer = answer.clone();
        let sheets = SheetCaptionActions {
            open: Rc::new(move |name, file_id, window: &mut Window, cx: &mut App| {
                let line = reads.clone();
                let arguments = format!("release, {file_id}");
                let answer = read_answer.borrow().clone();
                let read =
                    async move { line.call("read_release_document", &arguments, || answer).await };
                let (window, strings) = (window.window_handle().window_id(), &strings_of_read);
                ui_of_read.update(cx, |ui, cx| {
                    ui.open_document(window, name, read, &unanswered, strings.clone(), cx)
                });
            }),
            place: Rc::new(|_, _, _, _| panic!("the list has no sheet")),
            bind: Rc::new(|_, _, _, _, _| panic!("the list has no sheet")),
            choices: SheetLineSource::Listed(BugReports::new(Arc::new(
                RecordingBugReporter::default(),
            ))),
        };
        let rows = form.snapshot().files.clone().expect("the form has a Files read");
        Self {
            ui,
            alert,
            answer,
            viewer: None,
            sheets,
            rows: rows.into(),
            images,
            opened_images,
            stack,
            strings,
            theme,
        }
    }

    fn follow_document(
        &mut self,
        ui: Entity<UiStore>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        match (ui.read(cx).document().cloned(), self.viewer) {
            (Some(document), None) => {
                let done = Rc::new(move |_: &mut Window, cx: &mut App| {
                    ui.update(cx, |ui, cx| ui.dismiss_document(cx))
                });
                self.viewer = Some(GpuiDocumentViewer::present(
                    &self.stack,
                    document.name.into(),
                    document.text.into(),
                    done,
                    self.strings.clone(),
                    self.theme.clone(),
                    window,
                    cx,
                ));
            }
            (None, Some(viewer)) => {
                self.viewer = None;
                self.stack.update(cx, |stack, cx| stack.withdraw(viewer, window, cx));
            }
            _ => {}
        }
    }
}

impl Render for Documents {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let theme = self.theme.read(cx).theme();
        let images = self
            .images
            .clone()
            .map(|(list, images)| GpuiImportImages::new(list, images, self.strings.clone(), theme));
        let files = GpuiReleaseFiles {
            list: ReleaseFileList::Release { rows: self.rows.clone(), sheets: self.sheets.clone() },
            stack: self.stack.clone(),
            strings: self.strings.clone(),
            theme,
            enabled: true,
        };
        div().id("documents").size_full().overflow_y_scroll().children(images).child(files)
    }
}

fn image(stem: &str) -> BridgeReleaseImage {
    BridgeReleaseImage {
        file_id: stem.into(),
        name: format!("{stem}.png"),
        source: BridgeGallerySource::ReleaseFile { file_id: stem.into() },
        key: BridgeCoverKey::File { file_id: stem.into() },
    }
}

/// Opens a release's `rip.log`, with its `front` and `back` pictures when `pictured`.
pub(super) async fn open(pictured: bool) -> ComponentWindow<EditorHost<Documents>> {
    let mut snapshot = opening();
    let log = BridgeMappingFile {
        file_id: "rip.log".into(),
        name: "rip.log".into(),
        size: 4_000,
        audition: None,
        role: BridgeMappingRole::Document,
    };
    snapshot.files = Some(vec![BridgeMappingFileRow::File { file: log }]);
    let change = |_: &mut bae_gpui_fake_core::FakeReleaseEditSnapshot,
                  change: &bae_gpui_bae_kit_services::ReleaseFormChange| {
        panic!("the Files list changes nothing, not {change:?}")
    };
    let build: fn(PartSetup, &mut Window, &mut Context<Documents>) -> Documents = if pictured {
        |setup, window, cx| Documents::new(setup, &["front", "back"], window, cx)
    } else {
        |setup, window, cx| Documents::new(setup, &[], window, cx)
    };
    EditorHost::open(snapshot, change, build, |_, _, _, _| {}).await
}

/// The document the store holds, as its name and text.
pub(super) fn document(
    fixture: &ComponentWindow<EditorHost<Documents>>,
) -> Option<(String, String)> {
    let view = fixture.window;
    fixture.app.cx.read(|cx| {
        let ui = view.read(cx).expect("the window is open").part.read(cx).ui.read(cx);
        ui.document().map(|document| (document.name.clone(), document.text.clone()))
    })
}
