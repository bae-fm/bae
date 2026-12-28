//! The pane for several folders over a fake import list.

use std::{io, rc::Rc, sync::Arc};

use bae_gpui_bae_kit::{
    diagnostics::BugReports, theme::GpuiWindowTheme, BridgeCandidateAction,
    BridgeCandidateActionGroup, BridgeDropboxLocation, BridgeImportDestination,
    BridgeImportFastValue, BridgeImportFastValueChange, BridgeImportListFolds,
    BridgeImportListOrder, BridgeImportListRequest, BridgeImportListView, BridgePendingFilter,
    BridgeRecordedStorage, BridgeSelectionActionProgress, BridgeSelectionOffer,
    BridgeSelectionSummary, BridgeStorageLocation, BridgeTriageTab, RecordingBugReporter,
};
use bae_gpui_bae_kit_services::ConfigStore;
use bae_gpui_bae_kit_store::UnansweredCount;
use bae_gpui_fake_core::{
    fake_config, fake_seed, FakeImportList, FakeImportListFixtures, OwedAnswers, SettleStep,
};
use bae_gpui_import_window::GpuiImportBulk;
use bae_gpui_services::import_selection::ImportSelection;
use bae_gpui_shots_harness::{component_settle, BaeShotLook, Scene};
use gpui::{
    AnyElement, AnyWindowHandle, App, AppContext, Entity, Global, HeadlessAppContext, IntoElement,
    Task, Window,
};

use crate::{
    gpui_presentations::stack,
    scenes::{component, preview, ComponentDraw},
};

/// The line the pane's reads answer on, until the capture ends.
struct Line(OwedAnswers);

impl Global for Line {}

/// What a scene's pane shows.
#[derive(Clone, Copy)]
enum Shown {
    Several,
    ToTheCloud,
    TwoFolders { combinable: bool },
    NothingOffered,
    Running,
}

pub(super) const SCENES: [Scene<ComponentDraw>; 6] = [
    component("gpui.component.import-bulk.several", |window, cx| pane(Shown::Several, window, cx)),
    component("gpui.component.import-bulk.to-the-cloud", |window, cx| {
        pane(Shown::ToTheCloud, window, cx)
    }),
    component("gpui.component.import-bulk.two-folders", |window, cx| {
        pane(Shown::TwoFolders { combinable: false }, window, cx)
    }),
    component("gpui.component.import-bulk.two-folders-combinable", |window, cx| {
        pane(Shown::TwoFolders { combinable: true }, window, cx)
    }),
    component("gpui.component.import-bulk.nothing-offered", |window, cx| {
        pane(Shown::NothingOffered, window, cx)
    }),
    component("gpui.component.import-bulk.running", |window, cx| pane(Shown::Running, window, cx)),
];

fn summary(shown: Shown) -> BridgeSelectionSummary {
    use BridgeCandidateAction as Action;
    use BridgeCandidateActionGroup as Group;
    let (count, groups) = match shown {
        Shown::Several | Shown::ToTheCloud | Shown::Running => (
            5,
            vec![
                (
                    Group::Importing,
                    vec![
                        (Action::Import, 2),
                        (Action::CancelImport, 0),
                        (Action::Combine, 0),
                        (Action::Separate, 0),
                    ],
                ),
                (
                    Group::Metadata,
                    vec![
                        (Action::Identify, 5),
                        (Action::CancelIdentification, 0),
                        (Action::RetryIdentification, 1),
                        (Action::ResetToFileMetadata, 5),
                        (Action::ClearMetadata, 5),
                    ],
                ),
                (Group::Placement, vec![(Action::Skip, 5), (Action::Restore, 0)]),
                (Group::Folder, vec![(Action::RevealFolder, 5)]),
            ],
        ),
        Shown::TwoFolders { combinable } => (
            2,
            vec![
                (
                    Group::Importing,
                    vec![(Action::Import, 1), (Action::Combine, if combinable { 2 } else { 0 })],
                ),
                (
                    Group::Metadata,
                    vec![(Action::ResetToFileMetadata, 2), (Action::ClearMetadata, 2)],
                ),
                (Group::Placement, vec![(Action::Skip, 2)]),
                (Group::Folder, vec![(Action::RevealFolder, 2)]),
            ],
        ),
        Shown::NothingOffered => (2, Vec::new()),
    };
    let offers = groups
        .into_iter()
        .flat_map(|(group, actions)| {
            actions.into_iter().map(move |(action, count)| BridgeSelectionOffer {
                action,
                count,
                enabled: count > 0,
                group,
            })
        })
        .collect();
    BridgeSelectionSummary { count, single: None, offers }
}

fn request() -> BridgeImportListRequest {
    BridgeImportListRequest {
        view: BridgeImportListView {
            tab: BridgeTriageTab::Pending,
            filter_text: String::new(),
            pending_filter: BridgePendingFilter::All,
            order: BridgeImportListOrder::NewestFirst,
        },
        folds: BridgeImportListFolds::Only { groups: Vec::new() },
    }
}

/// Where the cloud scene's library syncs to, and no other scene's.
fn recorded(shown: Shown) -> BridgeRecordedStorage {
    let location = matches!(shown, Shown::ToTheCloud).then(|| BridgeStorageLocation::Dropbox {
        location: BridgeDropboxLocation::SharedFolder { namespace_id: "library".into() },
        account_label: None,
        folder_label: None,
    });
    BridgeRecordedStorage { location, access: None }
}

fn pane(shown: Shown, window: &mut Window, cx: &mut App) -> AnyElement {
    let stack = stack(window, cx);
    let pane: Entity<Entity<GpuiImportBulk>> =
        window.use_keyed_state("import-bulk-preview", cx, |_, cx| {
            let line = OwedAnswers::default();
            let keys = vec![b"/music/Here".to_vec(), b"/music/There".to_vec()];
            let mut fixtures = FakeImportListFixtures::default();
            fixtures.selection.set(keys.clone(), vec![Ok(summary(shown))]);
            fixtures.action.set(
                (request(), BridgeCandidateAction::Identify, keys.clone()),
                vec![Ok(Vec::new())],
            );
            let fake = FakeImportList::new(line.clone(), fixtures);
            let look = BaeShotLook::COMPONENT;
            let strings = cx.new(|_| look.strings());
            let selection = cx.new(|_| {
                ImportSelection::new(
                    fake.calls(),
                    UnansweredCount::default(),
                    Rc::new(|error, _| panic!("{error}")),
                    strings.clone(),
                    Rc::new(|error, _| panic!("{error:?}")),
                    |error| panic!("{error}"),
                    BugReports::new(Arc::new(RecordingBugReporter::default())),
                )
            });
            selection.update(cx, |selection, cx| {
                selection.show_request(request());
                assert!(selection.select_only(keys.into_iter().collect(), cx));
                selection.open(cx).expect("the selection is read");
                if matches!(shown, Shown::Running) {
                    line.hold("run_selection_action");
                    let stored = Task::ready(Ok(()));
                    selection.run(BridgeCandidateAction::Identify, stored, cx);
                }
            });
            if matches!(shown, Shown::Running) {
                let progress =
                    BridgeSelectionActionProgress { completed: 2, total: 5, fraction: Some(0.4) };
                let source = fake.progress().expect("the running action follows its progress");
                source.owe(Ok(vec![BridgeImportFastValueChange {
                    key: Vec::new(),
                    value: Some(BridgeImportFastValue::SelectionActionProgress { progress }),
                }]));
            }
            cx.set_global(Line(line));
            let seed = fake_seed();
            let mut config = fake_config("import-bulk");
            config.import_destination = BridgeImportDestination::Cloud;
            let config = ConfigStore::new(config, seed.saving, recorded(shown), cx);
            let theme = GpuiWindowTheme::fixed(look.theme(), cx);
            cx.new(|cx| {
                GpuiImportBulk::new(
                    selection,
                    config,
                    stack,
                    strings,
                    theme,
                    Rc::new(|_, _, _| {}),
                    Rc::new(|_, _, _| {}),
                    cx,
                )
            })
        });
    preview(pane.read(cx).clone()).into_any_element()
}

/// Deliver what the pane reads, then settle as any component.
pub(super) fn settle(cx: &mut HeadlessAppContext, window: AnyWindowHandle) -> gpui::Result<()> {
    cx.run_until_parked();
    let line = cx.update(|cx| cx.global::<Line>().0.clone());
    while line.settle_step(false, 0).map_err(io::Error::other)? == SettleStep::Delivered {
        cx.run_until_parked();
    }
    component_settle(cx, window)
}
