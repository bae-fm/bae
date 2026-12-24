//! The pane beside the import list: which view shows for what is selected.

use bae_gpui_bae_kit::{
    strings::Strings, text, theme::GpuiWindowTheme, BridgeCandidateImportStatus,
    BridgeSingleSelection,
};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_components::GpuiContentUnavailable;
use bae_gpui_services::{
    desktop_subscriptions::{ImportSelectionObservation, InvalidCandidateSelectionObservation},
    import_selection::ImportSelection,
};
use gpui::{
    div, AnyView, App, Context, Empty, Entity, EntityId, IntoElement, ParentElement, Render,
    Styled, Subscription, Window,
};

/// The views the pane shows. Each follows the selection's reads itself.
pub(crate) struct ImportPaneViews {
    /// Above a found, importing or imported release, and empty for one read from one folder.
    pub(crate) combined: AnyView,
    pub(crate) found: AnyView,
    pub(crate) importing: AnyView,
    pub(crate) imported: AnyView,
    pub(crate) skipped: AnyView,
    pub(crate) several: AnyView,
}

#[derive(Clone, Copy, PartialEq)]
enum Shows {
    /// No folder is selected.
    Unselected,
    /// The selection, or the selected folder's reads, have not answered.
    Waiting,
    Found,
    Importing,
    Imported,
    Skipped,
    Several,
}

/// The pane draws again only when another of its views takes over, so an import's steps draw
/// in the importing view alone.
pub(crate) struct GpuiImportPane {
    selection: Entity<ImportSelection>,
    observation: Entity<ImportSelectionObservation>,
    invalid: Entity<InvalidCandidateSelectionObservation>,
    views: ImportPaneViews,
    strings: Entity<Strings>,
    theme: Entity<GpuiWindowTheme>,
    shows: Shows,
    /// The head of the folder the pane reads, whose import status picks the view.
    head: Option<(EntityId, Subscription)>,
    _subscriptions: [Subscription; 5],
}

impl GpuiImportPane {
    pub(crate) fn new(
        selection: Entity<ImportSelection>,
        observation: Entity<ImportSelectionObservation>,
        invalid: Entity<InvalidCandidateSelectionObservation>,
        views: ImportPaneViews,
        strings: Entity<Strings>,
        theme: Entity<GpuiWindowTheme>,
        cx: &mut Context<Self>,
    ) -> Self {
        let subscriptions = [
            cx.observe(&selection, |pane, _, cx| pane.follow(cx)),
            cx.observe(&observation, |pane, _, cx| pane.follow(cx)),
            cx.observe(&invalid, |pane, _, cx| pane.follow(cx)),
            cx.observe(&strings, |_, _, cx| cx.notify()),
            cx.observe(&theme, |_, _, cx| cx.notify()),
        ];
        let mut pane = Self {
            selection,
            observation,
            invalid,
            views,
            strings,
            theme,
            shows: Shows::Waiting,
            head: None,
            _subscriptions: subscriptions,
        };
        pane.follow(cx);
        pane
    }

    fn follow(&mut self, cx: &mut Context<Self>) {
        self.follow_head(cx);
        let shows = self.choose(cx);
        if self.shows != shows {
            self.shows = shows;
            cx.notify();
        }
    }

    fn follow_head(&mut self, cx: &mut Context<Self>) {
        let head = self.observation.read(cx).shown(cx).map(|reads| reads.head.clone());
        let Some(head) = head else {
            self.head = None;
            return;
        };
        if self.head.as_ref().is_none_or(|(shown, _)| *shown != head.entity_id()) {
            let changed = cx.observe(&head, |pane, _, cx| pane.follow(cx));
            self.head = Some((head.entity_id(), changed));
        }
    }

    fn choose(&self, cx: &App) -> Shows {
        let Some(summary) = self.selection.read(cx).summary() else { return Shows::Waiting };
        match &summary.single {
            None if summary.count == 0 => Shows::Unselected,
            None => Shows::Several,
            Some(BridgeSingleSelection::InvalidCandidate { .. }) => {
                match self.invalid.read(cx).shown(cx) {
                    Some(_) => Shows::Skipped,
                    None => Shows::Waiting,
                }
            }
            // The reads shown can still be the folder selected before, which stays until the
            // new one's have all answered.
            Some(BridgeSingleSelection::Candidate { .. }) => {
                let head = self
                    .observation
                    .read(cx)
                    .shown(cx)
                    .and_then(|reads| reads.head.read(cx).as_ref());
                let Some(head) = head else { return Shows::Waiting };
                match &head.import_status {
                    Some(BridgeCandidateImportStatus::Complete { .. }) => Shows::Imported,
                    Some(BridgeCandidateImportStatus::Importing { .. }) => Shows::Importing,
                    Some(BridgeCandidateImportStatus::Error { .. }) | None => Shows::Found,
                }
            }
        }
    }

    /// The view of one folder, under the folders a combined release is made of.
    fn folder(&self, view: &AnyView) -> gpui::AnyElement {
        div()
            .size_full()
            .flex()
            .flex_col()
            .child(self.views.combined.clone())
            .child(div().flex_1().min_h_0().child(view.clone()))
            .into_any_element()
    }
}

impl Render for GpuiImportPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        match self.shows {
            Shows::Unselected => {
                let strings = self.strings.read(cx);
                let title = text!(strings, Localizable, "Select a folder").into_owned();
                let description =
                    text!(strings, Localizable, "Choose a scanned folder to search for metadata.")
                        .into_owned();
                let unavailable = GpuiContentUnavailable {
                    title: title.into(),
                    description: Some(description.into()),
                    actions: Vec::new(),
                };
                unavailable.element(self.theme.read(cx).theme(), cx).into_any_element()
            }
            Shows::Waiting => Empty.into_any_element(),
            Shows::Found => self.folder(&self.views.found),
            Shows::Importing => self.folder(&self.views.importing),
            Shows::Imported => self.folder(&self.views.imported),
            Shows::Skipped => self.views.skipped.clone().into_any_element(),
            Shows::Several => self.views.several.clone().into_any_element(),
        }
    }
}
