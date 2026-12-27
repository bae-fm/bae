//! The pane of an imported folder: its line, that it was imported, and the editor of the library
//! release it became, with the folder's pictures as its scan read them.

use std::rc::Rc;

use bae_gpui_bae_kit::unless_released::UpdateUnlessReleased;
use bae_gpui_bae_kit::{
    bridge_words::{LocalizedFailure, StatusTone},
    strings::Strings,
    text,
    theme::GpuiWindowTheme,
    BridgeCandidateImportStatus, BridgeError, BridgeImportCandidateHead, BridgeImportedRelease,
};
use bae_gpui_bae_kit_services::{ImageCore, PersonSources, PreviewAudio, ReleaseEditing};
use bae_gpui_bae_kit_views::{
    control::Control, view_work_counter::ViewWorkCounter, FailureNotice, GpuiNotice, NoticeAction,
    NoticeHeading, NoticeLook, Presentations,
};
use bae_gpui_import_confirmation::ViewInLibrary;
use bae_gpui_services::{
    desktop_subscriptions::{Candidate, HeadWatch, ImportSelectionObservation},
    importer::Importer,
};
use gpui::{
    div, px, AnyElement, AppContext, Context, Empty, Entity, FocusHandle, IntoElement,
    ParentElement, Pixels, Render, Styled, Subscription, Task, Window,
};

use crate::{
    import_folder_pane::{candidate_line, folder_pane, CandidateLineInputs, ImportFolderPlaces},
    EditorPictures, GpuiReleaseEditorView, ImportImageList, ImportMappingFlow,
    ImportMappingServices, SavedReleaseEditorEvent, SavedReleaseEditorParts,
};

/// The height the pane keeps for the editor while it is read, or says why it could not be.
const PLACEHOLDER_HEIGHT: Pixels = px(280.);

/// What the pane is built from.
pub struct ImportFolderImportedParts<E, I: Importer, P: PreviewAudio, S, H: ImageCore> {
    mapping: Rc<ImportMappingServices<I, P>>,
    observation: Entity<ImportSelectionObservation>,
    places: ImportFolderPlaces,
    editor: SavedReleaseEditorParts<E, I, S, H>,
    view_in_library: ViewInLibrary,
    stack: Entity<Presentations>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
}

impl<E, I: Importer, P: PreviewAudio, S, H: ImageCore> ImportFolderImportedParts<E, I, P, S, H> {
    pub fn new(
        mapping: Rc<ImportMappingServices<I, P>>,
        observation: Entity<ImportSelectionObservation>,
        places: ImportFolderPlaces,
        editor: SavedReleaseEditorParts<E, I, S, H>,
        view_in_library: ViewInLibrary,
        stack: Entity<Presentations>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
    ) -> Self {
        Self { mapping, observation, places, editor, view_in_library, stack, strings, theme }
    }
}

/// The editor of the release, as far as its read has got.
enum Editor<E: ReleaseEditing, I: Importer, S, H: ImageCore> {
    /// The release's form is being read; dropping the task cancels the read.
    Reading {
        _read: Task<()>,
    },
    Failed(BridgeError),
    Open {
        view: Entity<GpuiReleaseEditorView<E, I, S, H>>,
        _events: Subscription,
    },
    /// The release left the library; the list then shows the folder as found.
    Gone,
}

/// The imported folder the pane shows.
struct Imported<E: ReleaseEditing, I: Importer, S, H: ImageCore> {
    reads: Candidate,
    release: BridgeImportedRelease,
    editor: Editor<E, I, S, H>,
    line: CandidateLineInputs,
    _images_changed: Subscription,
}

/// A completed import: the saved release's editor, with the source folder's pictures. It shows the
/// candidate the pane reads while its head says it was imported, and cannot change the candidate,
/// which holds no draft once imported.
pub struct GpuiImportFolderImported<
    E: ReleaseEditing,
    I: Importer,
    P: PreviewAudio,
    S: PersonSources,
    H: ImageCore,
> {
    parts: ImportFolderImportedParts<E, I, P, S, H>,
    shown: Option<Imported<E, I, S, H>>,
    head: HeadWatch,
    view_focus: FocusHandle,
    retry_focus: FocusHandle,
    details_focus: FocusHandle,
    _subscriptions: [Subscription; 3],
}

/// The release the head says was imported.
fn release(head: Option<&BridgeImportCandidateHead>) -> Option<BridgeImportedRelease> {
    match head?.import_status.as_ref()? {
        BridgeCandidateImportStatus::Complete { release } => Some(release.clone()),
        BridgeCandidateImportStatus::Importing { .. }
        | BridgeCandidateImportStatus::Error { .. } => None,
    }
}

impl<E, I, P, S, H> GpuiImportFolderImported<E, I, P, S, H>
where
    E: ReleaseEditing + 'static,
    I: Importer,
    P: PreviewAudio,
    S: PersonSources,
    H: ImageCore,
{
    pub fn new(
        parts: ImportFolderImportedParts<E, I, P, S, H>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = [
            cx.observe_in(&parts.observation, window, |pane, _, window, cx| {
                pane.follow(window, cx)
            }),
            cx.observe(&parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
        ];
        let mut pane = Self {
            parts,
            shown: None,
            head: HeadWatch::default(),
            view_focus: cx.focus_handle(),
            retry_focus: cx.focus_handle(),
            details_focus: cx.focus_handle(),
            _subscriptions: subscriptions,
        };
        pane.follow(window, cx);
        pane
    }

    /// Takes the candidate the pane reads now, while it is an imported one.
    fn follow(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let reads = self.parts.observation.read(cx).shown(cx).cloned();
        self.head.follow(reads.as_ref().map(|reads| &reads.head), |head| {
            cx.observe_in(head, window, |pane, _, window, cx| pane.follow(window, cx))
        });
        let next = reads.and_then(|reads| {
            let head = reads.head.read(cx).as_ref();
            let release = release(head)?;
            let line = CandidateLineInputs::of(head?);
            Some((reads, release, line))
        });
        let Some((reads, release, line)) = next else {
            if self.shown.take().is_some() {
                cx.notify();
            }
            return;
        };
        let shown = self.shown.as_ref().map(|shown| shown.reads.head.entity_id());
        if shown == Some(reads.head.entity_id()) {
            self.changed(release, line, window, cx);
            self.show_enabled(window, cx);
            return;
        }
        let images_changed = cx.observe(&reads.images, |pane, _, cx| pane.show_pictures(cx));
        let editor = Editor::Reading { _read: self.read(release.release_id.clone(), window, cx) };
        self.shown =
            Some(Imported { reads, release, editor, line, _images_changed: images_changed });
        cx.notify();
    }

    /// Reads the release again where the head names another, and draws again where the release's
    /// album or the line changed.
    fn changed(
        &mut self,
        next: BridgeImportedRelease,
        line: CandidateLineInputs,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let shown = self.shown.as_ref().expect("the release is the shown folder's");
        // A release filed under another album is still this release, whose editor stays.
        let another = next.release_id != shown.release.release_id;
        let changed = next != shown.release || line != shown.line;
        let editor = another.then(|| self.read(next.release_id.clone(), window, cx));
        let shown = self.shown.as_mut().expect("the release is the shown folder's");
        (shown.release, shown.line) = (next, line);
        if let Some(reading) = editor {
            shown.editor = Editor::Reading { _read: reading };
        }
        if changed {
            cx.notify();
        }
    }

    fn read(&self, release: String, window: &mut Window, cx: &mut Context<Self>) -> Task<()> {
        let read = self.parts.editor.read_form(release.clone());
        cx.spawn_in(window, async move |pane, cx| {
            let answer = read.await;
            let shown =
                pane.update_in(cx, |pane, window, cx| pane.opened(release, answer, window, cx));
            if let Err(closed) = shown {
                tracing::debug!(%closed, "No pane to show the release in");
            }
        })
    }

    fn opened(
        &mut self,
        release: String,
        answer: Result<E::Form, BridgeError>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let editor = match answer {
            Ok(form) => {
                let pictures = EditorPictures::Folder(self.pictures(cx));
                let parts = self.parts.editor.clone();
                let view = cx.new(|cx| {
                    GpuiReleaseEditorView::new(parts, release, form, pictures, window, cx)
                });
                let events = cx.subscribe(&view, |pane, _, event, cx| pane.heard(event, cx));
                Editor::Open { view, _events: events }
            }
            Err(error) => Editor::Failed(error),
        };
        let shown = self.shown.as_mut().expect("a read ends with the folder it was for");
        shown.editor = editor;
        self.show_enabled(window, cx);
        cx.notify();
    }

    /// Turns the release's editor off once the person has selected another folder, as the pane
    /// of a folder with a draft does.
    fn show_enabled(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(Imported { reads, editor: Editor::Open { view, .. }, .. }) = &self.shown else {
            return;
        };
        let enabled = self.parts.mapping.is_selected(&reads.key, cx);
        view.update(cx, |view, cx| view.set_enabled(enabled, window, cx));
    }

    /// Drops the editor of a release that was deleted while it was open.
    fn heard(&mut self, event: &SavedReleaseEditorEvent, cx: &mut Context<Self>) {
        match event {
            SavedReleaseEditorEvent::Gone => {
                if let Some(shown) = &mut self.shown {
                    shown.editor = Editor::Gone;
                    cx.notify();
                }
            }
            SavedReleaseEditorEvent::Saved { .. } => {}
        }
    }

    /// The folder's pictures, while it has any.
    fn pictures(&self, cx: &Context<Self>) -> Option<ImportImageList> {
        let reads = &self.shown.as_ref()?.reads;
        let images = reads.images.read(cx).as_ref()?;
        let actions =
            ImportMappingFlow::reading_actions(reads.key.clone(), &self.parts.mapping, cx);
        Some(ImportImageList::Folder {
            key: reads.key.clone(),
            images: images.images.clone().into(),
            open: actions.open_images,
        })
    }

    fn show_pictures(&mut self, cx: &mut Context<Self>) {
        let pictures = self.pictures(cx);
        if let Some(Imported { editor: Editor::Open { view, .. }, .. }) = &self.shown {
            view.update(cx, |view, cx| view.set_folder_pictures(pictures, cx));
        }
    }

    fn retry(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let shown = self.shown.as_ref().expect("Retry is a shown folder's");
        let release = shown.release.release_id.clone();
        let reading = self.read(release, window, cx);
        self.shown.as_mut().expect("the retry is the shown folder's").editor =
            Editor::Reading { _read: reading };
        cx.notify();
    }

    /// The line that says the folder was imported, with the way to its album.
    fn imported_line(&self, album: String, cx: &mut Context<Self>) -> AnyElement {
        let theme = self.parts.theme.read(cx).theme();
        let strings = self.parts.strings.read(cx);
        let title = text!(strings, Localizable, "Imported").into_owned();
        let heading =
            NoticeHeading::Titled { title: title.into(), advice: None, listed: Vec::new() };
        let mut notice = GpuiNotice::new(
            "import-imported",
            heading,
            StatusTone::Success,
            NoticeLook::Filled(Default::default()),
        );
        let label = text!(strings, Localizable, "View in library").into_owned();
        let control = Control::new("import-view-in-library", label, &self.view_focus);
        let view = self.parts.view_in_library.clone();
        notice.action =
            Some(NoticeAction::new(control, move |window, cx| view(&album, window, cx)));
        notice.element(theme, strings, cx)
    }

    /// The editor, or what stands in its place until it is read.
    fn editor(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let placeholder = || div().w_full().min_h(PLACEHOLDER_HEIGHT);
        match &self.shown.as_ref()?.editor {
            Editor::Reading { .. } => Some(placeholder().into_any_element()),
            Editor::Open { view, .. } => Some(view.clone().into_any_element()),
            Editor::Gone => None,
            Editor::Failed(error) => {
                // A failure with no words is a read the closing library cancelled.
                let failure = error.display_error(self.parts.strings.read(cx))?;
                let theme = self.parts.theme.read(cx).theme();
                let pane = cx.weak_entity();
                let retry = Rc::new(move |window: &mut Window, cx: &mut gpui::App| {
                    pane.update_unless_released(cx, |pane, cx| pane.retry(window, cx));
                });
                let notice = FailureNotice {
                    id: "import-imported-failure",
                    title: None,
                    error: &failure,
                    look: NoticeLook::Centered(Default::default()),
                    retry: Some((retry, &self.retry_focus)),
                    details_focus: self.details_focus.clone(),
                }
                .element(
                    self.parts.stack.downgrade(),
                    &self.parts.strings,
                    theme,
                    cx,
                );
                Some(
                    placeholder()
                        .flex()
                        .flex_col()
                        .justify_center()
                        .child(notice)
                        .into_any_element(),
                )
            }
        }
    }
}

impl<E, I, P, S, H> Render for GpuiImportFolderImported<E, I, P, S, H>
where
    E: ReleaseEditing + 'static,
    I: Importer,
    P: PreviewAudio,
    S: PersonSources,
    H: ImageCore,
{
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let Some(shown) = &self.shown else { return Empty.into_any_element() };
        let Some(head) = shown.reads.head.read(cx).clone() else {
            return Empty.into_any_element();
        };
        let album = shown.release.album_id.clone();
        let theme = self.parts.theme.read(cx).theme();
        let line = candidate_line(&head, &self.parts.places, &self.parts.mapping, theme);
        let line = self.parts.strings.update(cx, |strings, cx| line.element(strings, window, cx));
        let imported = self.imported_line(album, cx);
        let editor = self.editor(cx);
        folder_pane("import-imported", [line, imported].into_iter().chain(editor))
    }
}
