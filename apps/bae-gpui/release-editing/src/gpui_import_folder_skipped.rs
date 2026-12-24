//! The pane of a skipped folder.

use std::rc::Rc;

use bae_gpui_bae_kit::{strings::Strings, theme::GpuiWindowTheme, BridgeTriageTab};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore, PreviewAudio};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_services::{
    desktop_subscriptions::{InvalidCandidateSelectionObservation, InvalidFolder},
    importer::Importer,
};
use gpui::{Context, Empty, Entity, IntoElement, Render, Subscription, Window};

use crate::{
    import_folder_pane::{folder_pane, ImportFolderPlaces},
    GpuiImportFolderLine, GpuiImportImages, GpuiInvalidCandidateCard, GpuiReleaseFiles,
    ImportImageList, ImportMappingActions, ImportMappingFlow, ImportMappingServices,
    ReleaseFileList,
};

/// What the pane is built from.
pub struct ImportFolderSkippedParts<I: Importer, P: PreviewAudio, H: ImageCore> {
    /// What opens and plays the folder's files.
    mapping: Rc<ImportMappingServices<I, P>>,
    observation: Entity<InvalidCandidateSelectionObservation>,
    places: ImportFolderPlaces,
    images: ImageStore<H>,
    stack: Entity<Presentations>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
}

impl<I: Importer, P: PreviewAudio, H: ImageCore> ImportFolderSkippedParts<I, P, H> {
    pub fn new(
        mapping: Rc<ImportMappingServices<I, P>>,
        observation: Entity<InvalidCandidateSelectionObservation>,
        places: ImportFolderPlaces,
        images: ImageStore<H>,
        stack: Entity<Presentations>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
    ) -> Self {
        Self { mapping, observation, places, images, stack, strings, theme }
    }
}

/// The folder the pane shows.
struct ShownFolder {
    reads: InvalidFolder,
    actions: ImportMappingActions,
    _reads: [Subscription; 3],
}

/// A folder that failed validation, looked into the way a Found release is and read-only: its
/// line, its card with why it can't be imported, its images and every other file it holds, which a
/// person can hear and open. It keeps the previous folder until the reads of the next one have
/// answered, and draws nothing once the folder leaves the list.
pub struct GpuiImportFolderSkipped<I: Importer, P: PreviewAudio, H: ImageCore> {
    parts: ImportFolderSkippedParts<I, P, H>,
    shown: Option<ShownFolder>,
    _observation: [Subscription; 3],
}

impl<I: Importer, P: PreviewAudio, H: ImageCore> GpuiImportFolderSkipped<I, P, H> {
    pub fn new(parts: ImportFolderSkippedParts<I, P, H>, cx: &mut Context<Self>) -> Self {
        let observation = [
            cx.observe(&parts.observation, |folder, _, cx| folder.follow(cx)),
            cx.observe(&parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
        ];
        let mut folder = Self { parts, shown: None, _observation: observation };
        folder.follow(cx);
        folder
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let next = self.parts.observation.read(cx).shown(cx).cloned();
        let shown = self.shown.as_ref().map(|shown| shown.reads.head.entity_id());
        if next.as_ref().map(|next| next.head.entity_id()) == shown {
            return;
        }
        self.shown = next.map(|reads| {
            let subscriptions = [
                cx.observe(&reads.head, |_, _, cx| cx.notify()),
                cx.observe(&reads.files, |_, _, cx| cx.notify()),
                cx.observe(&reads.images, |_, _, cx| cx.notify()),
            ];
            let actions = ImportMappingFlow::actions(reads.key.clone(), &self.parts.mapping);
            ShownFolder { reads, actions, _reads: subscriptions }
        });
        cx.notify();
    }
}

impl<I: Importer, P: PreviewAudio, H: ImageCore> Render for GpuiImportFolderSkipped<I, P, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let Some(shown) = &self.shown else { return Empty.into_any_element() };
        let Some(head) = shown.reads.head.read(cx).clone() else {
            return Empty.into_any_element();
        };
        let theme = self.parts.theme.read(cx).theme();
        let places = &self.parts.places;
        let show_in_queue = places.show_in_queue.clone();
        let key = shown.reads.key.clone();
        let line = GpuiImportFolderLine {
            id: "import-folder-line".into(),
            tab: Some(BridgeTriageTab::Skipped),
            folder_name: head.source_folder_name.clone().into(),
            folder_paths: vec![head.folder_path.clone()],
            navigate: Rc::new(move |window, cx| show_in_queue(key.clone(), window, cx)),
            show_folder: places.show_folder.clone(),
            report: places.report.clone(),
            theme,
        };
        let card =
            GpuiInvalidCandidateCard { id: "import-folder-card".into(), candidate: head, theme };
        let pictures = shown.reads.images.read(cx).as_ref();
        let pictures = pictures.filter(|read| !read.images.is_empty()).map(|read| {
            let list = ImportImageList::Folder {
                key: shown.reads.key.clone(),
                images: read.images.clone().into(),
                open: shown.actions.open_images.clone(),
            };
            let (images, strings) = (self.parts.images.clone(), self.parts.strings.clone());
            GpuiImportImages::new(list, images, strings, theme)
        });
        let files = shown.reads.files.read(cx).as_ref();
        let files = files.filter(|read| !read.files.is_empty()).map(|read| GpuiReleaseFiles {
            list: ReleaseFileList::SkippedFolder {
                files: read.files.clone().into(),
                open: shown.actions.sheet_caption.open.clone(),
                audition: shown.actions.audition.clone(),
            },
            stack: self.parts.stack.clone(),
            strings: self.parts.strings.clone(),
            theme,
            enabled: true,
        });
        let (line, card) = self.parts.strings.update(cx, |strings, cx| {
            let line = line.element(strings, window, cx);
            (line, card.element(&self.parts.images, strings, window, cx))
        });
        let parts = [line, card].into_iter();
        let pictures = pictures.map(IntoElement::into_any_element);
        let files = files.map(IntoElement::into_any_element);
        folder_pane("import-folder-skipped", parts.chain(pictures).chain(files))
    }
}
