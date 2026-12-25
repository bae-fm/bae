//! The identification search's components: a folder's identifiers, and the pressings a
//! catalog found, as the pane that shows them draws and picks them.

mod autocomplete_prefix_match_tests;
mod autocomplete_text_field_tests;
mod browser_stage;
mod candidate_identify_follower_tests;
mod find_online_pane_tests;
mod find_online_searching_tests;
mod gpui_identifier_chip_values_tests;
mod gpui_identify_bar_tests;
mod gpui_identify_bar_wrap_tests;
mod gpui_import_folder_line_tests;
mod gpui_import_identify_tests;
mod gpui_import_progress_tests;
mod identifier_band_tests;
mod import_search_form_view_tests;
mod needs_you_reason_tests;
mod redundant_icons_hidden_tests;
mod release_selection_failure_tests;
mod title_search_chip_off_tests;
mod triage_row_identified_tests;

use std::{cell::Cell, rc::Rc};

use bae_gpui_bae_kit::{
    strings::Strings, BridgeBarcodeStep, BridgeCatalogStep, BridgeDiscIdStep, BridgeError,
    BridgeIdentifierKind, BridgeIdentifyRun, BridgeIsrcStep, BridgePressing, BridgePressingLink,
    BridgeReleaseGroup, BridgeSearchStep,
};
use bae_gpui_bae_kit_views::{focus, view_work_counter::ViewWorkCounter, Presentations};
use bae_gpui_fake_core::{FakeBridgeHost, FakeImporter, RecordedCall};
use bae_gpui_fixtures::pressings;
use bae_gpui_release_editing::{
    GpuiPickStep, GpuiPressingTable, GpuiReleaseCard, GpuiReleaseGroup, PressingActions,
    PressingColumns, RowPick,
};
use bae_gpui_services::candidate_picks::CandidatePicks;
use bae_gpui_work_budgets::pressing_answer;
use gpui::{
    div, px, AnyView, AppContext, Context, Entity, FocusHandle, IntoElement, ParentElement, Pixels,
    Render, Styled, Window,
};

use crate::{component_window::ComponentWindow, stage::theme, test_strings::english, FakeApp};

/// A run of a folder that states no identifier.
fn bare_run() -> BridgeIdentifyRun {
    BridgeIdentifyRun {
        providers: Vec::new(),
        disc_id: BridgeDiscIdStep::Absent,
        barcode: BridgeBarcodeStep::Absent,
        catalog: BridgeCatalogStep::NoneFound,
        isrc: BridgeIsrcStep::Absent,
        search: BridgeSearchStep::NotNeeded,
        found_kinds: Vec::new(),
        reading_artwork: false,
    }
}

const KEY: &[u8] = b"candidate";
const AUDIO: &str = "scanned-audio-a";
const SELECT: &str = "select_candidate_release";

/// The 1992 CD, then a second CD of the album on another catalog number.
const FIRST: &str = "pressing:MusicBrainz:hr-1042-mb";
const SECOND: &str = "pressing:MusicBrainz:hr-1043-mb";
/// The Retry under the first row's failure.
const FIRST_RETRY: &str = "pressing:MusicBrainz:hr-1042-mb-retry-button";
/// The Details of each row's failure.
const FIRST_DETAILS: &str = "pressing:MusicBrainz:hr-1042-mb-failure-details";
const SECOND_DETAILS: &str = "pressing:MusicBrainz:hr-1043-mb-failure-details";

fn two_pressings() -> Vec<BridgePressing> {
    let second = pressings::Listed { id: "hr-1043", catalog: "HR-1043", ..pressings::cd() };
    vec![pressings::pressing(pressings::cd()), pressings::pressing(second)]
}

/// The view that shows one folder's pressings, as Find online does.
struct Pane {
    groups: Vec<BridgeReleaseGroup>,
    kinds: Vec<BridgeIdentifierKind>,
    width: Pixels,
    picks: Entity<CandidatePicks<FakeImporter>>,
    /// The line under the row being read.
    step: AnyView,
    strings: Entity<Strings>,
    stack: Entity<Presentations>,
    root: FocusHandle,
    retried_unread: Rc<Cell<usize>>,
}

impl Render for Pane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        let picks = self.picks.read(cx);
        let failure = picks.failure(KEY).cloned();
        let loading = picks.loading_pick(KEY).map(|pick| pick.release.clone());
        let pick = self.picks.clone();
        let retried = self.retried_unread.clone();
        let actions = PressingActions {
            pick: Rc::new(move |link: BridgePressingLink, _, cx| {
                pick.update(cx, |picks, cx| {
                    drop(picks.pick(
                        KEY.to_vec(),
                        AUDIO.into(),
                        link,
                        gpui::Task::ready(Ok(())),
                        cx,
                    ));
                });
            }),
            retry_unread: Some(Rc::new(move |_, _| retried.set(retried.get() + 1))),
            open_link: Rc::new(|url, _, _| panic!("nothing opens {url}")),
            stack: self.stack.clone(),
            strings: self.strings.clone(),
        };
        let theme = theme();
        let table = self.strings.clone().update(cx, |strings, cx| {
            let loading = loading.as_ref().map(|release| RowPick { release, step: &self.step });
            let shown = self.groups.iter().flat_map(|group| GpuiReleaseGroup::shown(group, false));
            let columns = PressingColumns::measure(
                &self.kinds,
                shown.flat_map(|(_, rows)| rows),
                strings,
                window,
            );
            let mut albums = Vec::new();
            for group in &self.groups {
                let cover = GpuiReleaseCard::artwork(theme).face(None, None, cx);
                let album = GpuiReleaseGroup {
                    group,
                    cover,
                    shows_narrowed_out: false,
                    importing: false,
                    loading: loading.as_ref(),
                    failure: failure.as_ref(),
                    actions: &actions,
                    theme,
                };
                albums.extend(album.element(&columns, strings, window, cx));
            }
            GpuiPressingTable { columns: &columns, theme }.element(albums, strings, cx)
        });
        let pane = div().w(self.width).flex().child(table);
        let content = div().size_full().relative().child(pane).child(self.stack.clone());
        ViewWorkCounter::root(focus::window_root(content, &self.root), cx)
    }
}

/// A window of the pane over `rows` of one album, with each pick's answer as the test queued it.
struct Stage {
    window: ComponentWindow<Pane>,
    importer: std::sync::Arc<FakeImporter>,
}

impl Stage {
    async fn open(rows: Vec<BridgePressing>) -> Self {
        Self::sized(rows, Vec::new(), px(760.)).await
    }

    async fn sized(
        rows: Vec<BridgePressing>,
        kinds: Vec<BridgeIdentifierKind>,
        width: Pixels,
    ) -> Self {
        let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let importer = FakeImporter::new(app.host.line.clone());
        let commands = importer.clone();
        let window = ComponentWindow::open_in(app, move |window, cx| {
            let strings = cx.new(|_| english());
            let root = cx.focus_handle();
            root.focus(window, cx);
            let window_theme = bae_gpui_bae_kit::theme::GpuiWindowTheme::fixed(theme(), cx);
            let stack = cx.new(|cx| {
                Presentations::new(
                    root.clone(),
                    window_theme.clone(),
                    strings.clone(),
                    true,
                    window,
                    cx,
                )
            });
            let picks = cx.new(|_| {
                CandidatePicks::new(
                    commands,
                    strings.clone(),
                    Default::default(),
                    Rc::new(|error, _| panic!("{error}")),
                    |error| panic!("{error}"),
                )
            });
            cx.observe(&picks, |_, _, cx| cx.notify()).detach();
            let step = |picks: &CandidatePicks<FakeImporter>| {
                picks.loading_pick(KEY).and_then(|pick| pick.step.copied())
            };
            let step =
                cx.new(|cx| GpuiPickStep::new(&picks, step, window_theme, strings.clone(), cx));
            Pane {
                groups: vec![pressings::low_tide_hours(&["Low Tide Hours"], rows)],
                kinds,
                width,
                picks,
                step: step.into(),
                strings,
                stack,
                root,
                retried_unread: Rc::default(),
            }
        })
        .await;
        Self { window, importer }
    }

    /// Press `id`, whose pick core is asked for, then hand on the answer of its read.
    fn press_and_answer(&mut self, interaction: &'static str, id: &'static str) {
        let line = self.window.app.host.line.clone();
        line.hold(SELECT);
        self.window.input(interaction, |input| input.click(id));
        self.window.app.counted(pressing_answer("The read ends"), |_| line.release(SELECT));
    }

    /// The picks core was asked for, as the fake records them.
    fn picks(&self) -> Vec<RecordedCall> {
        let calls = self.window.app.host.line.calls();
        calls.into_iter().filter(|call| call.name == SELECT).collect()
    }

    fn times_painted(&mut self, words: &str) -> usize {
        self.window.times_painted(words)
    }

    fn retried_unread(&mut self) -> usize {
        let window = self.window.window;
        self.window.app.cx.update(|cx| window.read(cx).unwrap().retried_unread.get())
    }
}
