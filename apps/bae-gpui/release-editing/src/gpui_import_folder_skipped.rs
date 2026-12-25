//! The pane of a skipped folder.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings,
    theme::{GpuiTheme, GpuiWindowTheme, ThemeSpace},
    BridgeCandidateImages, BridgeInvalidCandidate, BridgeInvalidCandidateFiles, BridgeTriageTab,
};
use bae_gpui_bae_kit_services::{ImageCore, ImageStore, PreviewAudio};
use bae_gpui_bae_kit_views::{view_work_counter::ViewWorkCounter, MeasuredHeight, Presentations};
use bae_gpui_services::{
    desktop_subscriptions::{InvalidCandidateSelectionObservation, InvalidFolder},
    importer::Importer,
};
use gpui::{
    div, AnyElement, App, AppContext, Context, Empty, Entity, IntoElement, ParentElement, Render,
    StyleRefinement, Styled, Subscription, Task, Window,
};

use crate::{
    import_folder_pane::{folder_pane, ImportFolderPlaces},
    import_mapping_actions::OpenDocument,
    AuditionActions, GpuiImportFolderLine, GpuiImportImages, GpuiInvalidCandidateCard,
    GpuiReleaseFiles, ImportImageList, ImportMappingFlow, ImportMappingServices, OpenFile,
    ReleaseFileList,
};

/// The room of a card that fills the pane's width.
fn full_width() -> StyleRefinement {
    StyleRefinement::default().w_full()
}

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

/// The folder the pane shows: a view over each of its reads.
struct ShownFolder {
    head: Entity<Option<BridgeInvalidCandidate>>,
    line: Entity<FolderPart<Option<BridgeInvalidCandidate>>>,
    pictures: Entity<FolderPart<Option<BridgeCandidateImages>>>,
    files: Entity<FolderPart<Option<BridgeInvalidCandidateFiles>>>,
    _head: Subscription,
}

/// What a part draws of its read's answer.
type Draw<T> = Box<dyn Fn(&T, GpuiTheme, &mut Window, &mut App) -> Option<AnyElement>>;

/// One part of the pane, over one of the folder's reads, drawn again only when that read answers
/// or the words or colors change.
struct FolderPart<T: 'static> {
    read: Entity<T>,
    theme: Entity<GpuiWindowTheme>,
    draw: Draw<T>,
    height: MeasuredHeight,
    _subscriptions: [Subscription; 3],
}

impl<T: Clone + 'static> FolderPart<T> {
    fn new(
        read: Entity<T>,
        strings: &Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        draw: Draw<T>,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = [
            cx.observe(&read, |_, _, cx| cx.notify()),
            cx.observe(strings, |_, _, cx| cx.notify()),
            cx.observe(&theme, |_, _, cx| cx.notify()),
        ];
        let height = MeasuredHeight::default();
        Self { read, theme, draw, height, _subscriptions: subscriptions }
    }
}

impl<T: Clone + 'static> Render for FolderPart<T> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let value = self.read.read(cx).clone();
        let theme = self.theme.read(cx).theme();
        let content = (self.draw)(&value, theme, window, cx);
        let measure = self.height.measure(cx).absolute().inset_0();
        div().w_full().relative().children(content).child(measure)
    }
}

/// A folder that failed validation, looked into the way a Found release is and read-only: its
/// line, its card with why it can't be imported, its images and every other file it holds, which a
/// person can hear and open. It keeps the previous folder until the reads of the next one have
/// answered, and draws nothing once the folder leaves the list.
pub struct GpuiImportFolderSkipped<I: Importer, P: PreviewAudio, H: ImageCore> {
    parts: ImportFolderSkippedParts<I, P, H>,
    shown: Option<ShownFolder>,
    _observation: Subscription,
}

impl<I: Importer, P: PreviewAudio, H: ImageCore> GpuiImportFolderSkipped<I, P, H> {
    pub fn new(parts: ImportFolderSkippedParts<I, P, H>, cx: &mut Context<Self>) -> Self {
        let observation = cx.observe(&parts.observation, |folder, _, cx| folder.follow(cx));
        let mut folder = Self { parts, shown: None, _observation: observation };
        folder.follow(cx);
        folder
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        let next = self.parts.observation.read(cx).shown(cx).cloned();
        let shown = self.shown.as_ref().map(|shown| shown.head.entity_id());
        if next.as_ref().map(|next| next.head.entity_id()) == shown {
            return;
        }
        self.shown = next.map(|reads| self.show(reads, cx));
        cx.notify();
    }

    fn show(&self, reads: InvalidFolder, cx: &mut Context<Self>) -> ShownFolder {
        let writer = ImportMappingFlow::writer(reads.key.clone(), &self.parts.mapping);
        let actions = ImportMappingFlow::actions(reads.key.clone(), writer, &self.parts.mapping);
        let line = self.part(reads.head.clone(), self.draw_line(reads.key.clone()), cx);
        let pictures = self.draw_pictures(reads.key, actions.open_images);
        let pictures = self.part(reads.images, pictures, cx);
        let files = self.draw_files(actions.sheet_caption.open.clone(), actions.audition);
        let files = self.part(reads.files, files, cx);
        let head = cx.observe(&reads.head, |_, _, cx| cx.notify());
        ShownFolder { head: reads.head, line, pictures, files, _head: head }
    }

    fn part<T: Clone + 'static>(
        &self,
        read: Entity<T>,
        draw: Draw<T>,
        cx: &mut Context<Self>,
    ) -> Entity<FolderPart<T>> {
        let (strings, theme) = (&self.parts.strings, self.parts.theme.clone());
        cx.new(|cx| FolderPart::new(read, strings, theme, draw, cx))
    }

    /// The folder's line over its card.
    fn draw_line(&self, key: Vec<u8>) -> Draw<Option<BridgeInvalidCandidate>> {
        let (places, images) = (self.parts.places.clone(), self.parts.images.clone());
        let strings = self.parts.strings.clone();
        Box::new(move |head, theme, window, cx| {
            let head = head.clone()?;
            let (show_in_queue, key) = (places.show_in_queue.clone(), key.clone());
            let path = head.folder_path.clone();
            let line = GpuiImportFolderLine {
                id: "import-folder-line".into(),
                tab: Some(BridgeTriageTab::Skipped),
                folder_name: head.source_folder_name.clone().into(),
                folder_paths: Rc::new(move |_| Task::ready(Some(vec![path.clone()]))),
                navigate: Rc::new(move |window, cx| show_in_queue(key.clone(), window, cx)),
                show_folder: places.show_folder.clone(),
                report: places.report.clone(),
                theme,
            };
            let card = GpuiInvalidCandidateCard {
                id: "import-folder-card".into(),
                candidate: head,
                theme,
            };
            let (line, card) = strings.update(cx, |strings, cx| {
                let line = line.element(strings, window, cx);
                (line, card.element(&images, strings, window, cx))
            });
            let both = div().flex().flex_col().gap(ThemeSpace::GROUP).child(line).child(card);
            Some(both.into_any_element())
        })
    }

    /// The folder's images, while it has any.
    fn draw_pictures(&self, key: Vec<u8>, open: OpenFile) -> Draw<Option<BridgeCandidateImages>> {
        let (images, strings) = (self.parts.images.clone(), self.parts.strings.clone());
        Box::new(move |read, theme, _, _| {
            let read = read.as_ref()?;
            let list = ImportImageList::Folder {
                key: key.clone(),
                images: read.images.clone().into(),
                open: open.clone(),
            };
            let pictures = GpuiImportImages::new(list, images.clone(), strings.clone(), theme);
            Some(div().pt(ThemeSpace::GROUP).child(pictures).into_any_element())
        })
    }

    /// The folder's other files, while it has any.
    fn draw_files(
        &self,
        open: OpenDocument,
        audition: AuditionActions,
    ) -> Draw<Option<BridgeInvalidCandidateFiles>> {
        let (stack, strings) = (self.parts.stack.clone(), self.parts.strings.clone());
        Box::new(move |read, theme, _, _| {
            let read = read.as_ref()?;
            let files = GpuiReleaseFiles {
                list: ReleaseFileList::SkippedFolder {
                    files: read.files.clone().into(),
                    open: open.clone(),
                    audition: audition.clone(),
                },
                stack: stack.clone(),
                strings: strings.clone(),
                theme,
                enabled: true,
            };
            Some(div().pt(ThemeSpace::GROUP).child(files).into_any_element())
        })
    }
}

impl<I: Importer, P: PreviewAudio, H: ImageCore> Render for GpuiImportFolderSkipped<I, P, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let Some(shown) = &self.shown else { return Empty.into_any_element() };
        if shown.head.read(cx).is_none() {
            return Empty.into_any_element();
        }
        let parts = [
            shown.line.read(cx).height.cached(&shown.line, full_width()),
            shown.pictures.read(cx).height.cached(&shown.pictures, full_width()),
            shown.files.read(cx).height.cached(&shown.files, full_width()),
        ];
        // Each part keeps its own space above it, so one with nothing to show takes none.
        let column = div().w_full().flex().flex_col().children(parts);
        folder_pane("import-folder-skipped", [column.into_any_element()])
    }
}
