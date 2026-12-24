//! The pane of a folder that waits to import or imports: its line, how far the import has got,
//! and the release it makes, none of which takes a change.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    strings::Strings,
    text_direction::TextDirection,
    theme::{GpuiTheme, GpuiWindowTheme, ThemeRadius, ThemeSpace},
    BridgeCandidateImportStatus, BridgeCandidatePanePlacement, BridgeImportCandidateHead,
    BridgeImportStep, BridgePrepareStep, ImageTurn,
};
use bae_gpui_bae_kit_services::{ImageContent, ImageCore, ImageStore, PreviewAudio};
use bae_gpui_bae_kit_store::LatestStream;
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::{Artwork, ArtworkMask, GpuiProgressContainer};
use bae_gpui_services::{
    desktop_subscriptions::{Candidate, ImportSelectionObservation},
    importer::Importer,
};
use gpui::{
    div, px, AnyElement, Context, Empty, Entity, IntoElement, ParentElement, Pixels, Render,
    StyleRefinement, Styled, Subscription, Window,
};

use crate::{
    follow_import,
    import_folder_pane::{candidate_line, folder_pane, ImportFolderPlaces},
    import_progress, GpuiImportQueuedLine, GpuiImportReleaseSummary, ImportMappingServices,
    ImportReleaseSummary, ImportReleaseSummaryStyle,
};

const COVER: Pixels = px(200.);

/// What the pane is built from.
pub struct ImportFolderImportingParts<I: Importer, P: PreviewAudio, H: ImageCore> {
    mapping: Rc<ImportMappingServices<I, P>>,
    observation: Entity<ImportSelectionObservation>,
    places: ImportFolderPlaces,
    /// The share each running import has reached.
    percents: LatestStream<u32>,
    images: ImageStore<H>,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
}

impl<I: Importer, P: PreviewAudio, H: ImageCore> ImportFolderImportingParts<I, P, H> {
    pub fn new(
        mapping: Rc<ImportMappingServices<I, P>>,
        observation: Entity<ImportSelectionObservation>,
        places: ImportFolderPlaces,
        percents: LatestStream<u32>,
        images: ImageStore<H>,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
    ) -> Self {
        Self { mapping, observation, places, percents, images, strings, theme }
    }
}

/// What the pane itself draws of the head. A step the import moves to draws in its bar alone.
#[derive(PartialEq)]
struct Drawn {
    folder_name: String,
    /// Where the queue places the folder, which the line's tab names.
    placement: BridgeCandidatePanePlacement,
    queued: bool,
}

fn drawn(head: &BridgeImportCandidateHead, step: &BridgeImportStep) -> Drawn {
    Drawn {
        folder_name: head.candidate.source_folder_name.clone(),
        placement: head.placement.clone(),
        queued: matches!(step, BridgeImportStep::Preparing { step: BridgePrepareStep::Queued }),
    }
}

/// The step of the import the head says runs or waits.
fn step(head: Option<&BridgeImportCandidateHead>) -> Option<BridgeImportStep> {
    match head?.import_status.as_ref()? {
        BridgeCandidateImportStatus::Importing { step } => Some(step.clone()),
        BridgeCandidateImportStatus::Complete { .. }
        | BridgeCandidateImportStatus::Error { .. } => None,
    }
}

/// The import the pane shows.
struct Importing {
    reads: Candidate,
    drawn: Drawn,
    step: BridgeImportStep,
    /// The bar of the step, once the import has left the queue.
    progress: Option<Entity<GpuiProgressContainer>>,
    _subscriptions: [Subscription; 2],
}

/// A folder being imported, or waiting in the queue to import, read-only. It shows the
/// candidate the pane reads while its head says an import runs.
pub struct GpuiImportFolderImporting<I: Importer, P: PreviewAudio, H: ImageCore> {
    parts: ImportFolderImportingParts<I, P, H>,
    shown: Option<Importing>,
    _subscriptions: [Subscription; 3],
}

impl<I: Importer, P: PreviewAudio, H: ImageCore> GpuiImportFolderImporting<I, P, H> {
    pub fn new(parts: ImportFolderImportingParts<I, P, H>, cx: &mut Context<Self>) -> Self {
        let subscriptions = [
            cx.observe(&parts.observation, |pane, _, cx| pane.follow(cx)),
            cx.observe(&parts.strings, |_, _, cx| cx.notify()),
            cx.observe(&parts.theme, |_, _, cx| cx.notify()),
        ];
        let mut pane = Self { parts, shown: None, _subscriptions: subscriptions };
        pane.follow(cx);
        pane
    }

    /// Takes the candidate the pane reads now, while its import runs or waits.
    fn follow(&mut self, cx: &mut Context<Self>) {
        let reads = self.parts.observation.read(cx).shown(cx).cloned();
        let next = reads.and_then(|reads| {
            let head = reads.head.read(cx).as_ref();
            let step = step(head)?;
            let drawn = drawn(head?, &step);
            Some((reads, step, drawn))
        });
        let Some((reads, step, drawn)) = next else {
            if self.shown.take().is_some() {
                cx.notify();
            }
            return;
        };
        let shown = self.shown.as_ref().map(|shown| shown.reads.head.entity_id());
        if shown == Some(reads.head.entity_id()) {
            self.head_changed(cx);
            return;
        }
        let subscriptions = [
            cx.observe(&reads.head, |pane, _, cx| pane.head_changed(cx)),
            cx.observe(&reads.summary, |_, _, cx| cx.notify()),
        ];
        let progress = (!drawn.queued).then(|| self.bar(&reads.key, &step, cx));
        self.shown =
            Some(Importing { reads, drawn, step, progress, _subscriptions: subscriptions });
        cx.notify();
    }

    fn bar(
        &self,
        key: &[u8],
        step: &BridgeImportStep,
        cx: &mut Context<Self>,
    ) -> Entity<GpuiProgressContainer> {
        let percents = self.parts.percents.source(key.to_vec());
        let (strings, theme) = (self.parts.strings.clone(), self.parts.theme.clone());
        import_progress(strings, theme, &percents, step, cx)
    }

    /// Moves the bar to the head's step, and draws the pane again only where its own parts
    /// changed. A head with no running import leaves the pane as it was until its window shows
    /// another.
    fn head_changed(&mut self, cx: &mut Context<Self>) {
        let Some(shown) = &self.shown else { return };
        let head = shown.reads.head.read(cx).as_ref();
        let Some(next) = step(head) else { return };
        let next_drawn = drawn(head.expect("a step is a head's"), &next);
        let key = shown.reads.key.clone();
        let requeued = next_drawn.queued != shown.drawn.queued;
        let moved = next != shown.step;
        let progress = if requeued {
            (!next_drawn.queued).then(|| self.bar(&key, &next, cx))
        } else {
            if let Some(progress) = shown.progress.clone().filter(|_| moved) {
                follow_import(&progress, &self.parts.percents.source(key), &next, cx);
            }
            shown.progress.clone()
        };
        let shown = self.shown.as_mut().expect("the head is the shown import's");
        let changed = next_drawn != shown.drawn;
        (shown.drawn, shown.step, shown.progress) = (next_drawn, next, progress);
        if changed {
            cx.notify();
        }
    }

    /// The cover beside the release's lines.
    fn release(&self, theme: GpuiTheme, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let shown = self.shown.as_ref().expect("the release is a shown import's");
        let summary = shown.reads.summary.read(cx).clone();
        let artwork = Artwork {
            mask: ArtworkMask::Rounded(ThemeRadius::ARTWORK),
            ..Artwork::square(COVER, theme)
        };
        let cover = summary.as_ref().and_then(|summary| summary.cover.clone());
        let images = &self.parts.images;
        let (cover, lines) = self.parts.strings.update(cx, |strings, cx| {
            let cover = match cover.map(ImageContent::from) {
                None => artwork.face(None, None, cx),
                Some(cover) => artwork.load(
                    "import-importing-cover",
                    Some(cover),
                    ImageTurn::Focused,
                    images,
                    strings,
                    window,
                    cx,
                ),
            };
            let lines = summary.map(|summary| {
                GpuiImportReleaseSummary {
                    id: "import-importing-summary".into(),
                    summary: ImportReleaseSummary::from_summary(&summary, strings),
                    style: ImportReleaseSummaryStyle::Card,
                    title_accessory: None,
                    theme,
                }
                .element(strings, cx)
            });
            (cover, lines)
        });
        TextDirection::translated(self.parts.strings.read(cx))
            .row(div())
            .w_full()
            .items_start()
            .gap(ThemeSpace::EDGE)
            .child(div().flex_none().child(cover))
            .children(lines.map(|lines| div().flex_1().min_w_0().child(lines)))
            .into_any_element()
    }
}

impl<I: Importer, P: PreviewAudio, H: ImageCore> Render for GpuiImportFolderImporting<I, P, H> {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let Some(shown) = &self.shown else { return Empty.into_any_element() };
        let Some(head) = shown.reads.head.read(cx).clone() else {
            return Empty.into_any_element();
        };
        let theme = self.parts.theme.read(cx).theme();
        let progress = match &shown.progress {
            Some(progress) => {
                let room =
                    StyleRefinement::default().w_full().h(GpuiProgressContainer::line_height());
                progress.clone().cached(room).into_any_element()
            }
            None => GpuiImportQueuedLine { theme }.element(self.parts.strings.read(cx), cx),
        };
        let line = candidate_line(&head, &self.parts.places, &self.parts.mapping, theme);
        let line = self.parts.strings.update(cx, |strings, cx| line.element(strings, window, cx));
        let release = self.release(theme, window, cx);
        folder_pane("import-importing", [line, progress, release])
    }
}
