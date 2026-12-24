//! The harness that draws the import list's rows in one column, as the list's table draws them.

use std::{cell::RefCell, rc::Rc, sync::Arc};

use bae_gpui_app_test_support::HarnessWindow;
use bae_gpui_bae_kit::{
    theme::GpuiWindowTheme, BridgeAlbumLine, BridgeCreditLine, BridgeCreditedName,
    BridgeImportedRelease, BridgeInvalidCandidate, BridgeTriageGroup, BridgeTriageImportStatus,
    BridgeTriageListLiveState, BridgeTriagePlacement, BridgeTriageReading, BridgeTriageRow,
    BridgeTriageRowStatus, BridgeTriageStateLine,
};
use bae_gpui_bae_kit_services::ImageStore;
use bae_gpui_bae_kit_store::{LatestFeed, LatestStream, OutboxStore};
use bae_gpui_bae_kit_views::focus::kept_focus;
use bae_gpui_fake_core::{FakeBridgeHost, FakeImages, FakeStream};
use bae_gpui_import_window::{
    CandidateActionMenu, GpuiImportGroupHeader, GpuiImportRow, ImportListEntryActions,
    ImportListRowEnvironment, InvalidCandidateRow,
};
use bae_gpui_services::import_candidate_action_offer::ImportCandidateActionOffer;
use gpui::{
    div, px, AnyElement, AnyView, App, AppContext, Entity, IntoElement, ParentElement,
    StyleRefinement, Styled, Window,
};

use crate::{stage, test_strings::english, FakeApp};

/// The list's width, as the previews draw it.
const WIDTH: f32 = 420.;

/// One item of the column.
enum Drawn {
    Row(Entity<GpuiImportRow<FakeImages>>),
    Header { group: BridgeTriageGroup, expanded: bool },
    Invalid(BridgeInvalidCandidate),
}

/// The handlers' calls, in order.
pub(super) type Asked = Rc<RefCell<Vec<String>>>;

pub(super) struct ImportRows {
    pub(super) app: FakeApp,
    pub(super) input: HarnessWindow,
    pub(super) environment: ImportListRowEnvironment<FakeImages>,
    pub(super) actions: ImportListEntryActions,
    asked: Asked,
    /// What a candidate row's menu offers.
    pub(super) offers: Rc<RefCell<Vec<ImportCandidateActionOffer>>>,
    drawn: Rc<RefCell<Vec<Drawn>>>,
    percents: Arc<FakeStream<(Vec<u8>, Option<u32>)>>,
    feed: LatestFeed<u32>,
}

pub(super) fn actions(
    asked: &Asked,
    offers: &Rc<RefCell<Vec<ImportCandidateActionOffer>>>,
) -> ImportListEntryActions {
    let ask = |asked: &Asked| {
        let asked = asked.clone();
        move |what: String| asked.borrow_mut().push(what)
    };
    let (expand, combine, separate) = (ask(asked), ask(asked), ask(asked));
    let (library, folder, perform) = (ask(asked), ask(asked), ask(asked));
    let offers = offers.clone();
    ImportListEntryActions {
        set_group_expanded: Rc::new(move |group, expanded, _, _| {
            expand(format!("expand {} {expanded}", group.name))
        }),
        combine_folder: Rc::new(move |key, _, _| {
            combine(format!("combine {}", String::from_utf8_lossy(&key.relative_folder)))
        }),
        separate: Rc::new(move |key, _, _| {
            separate(format!("separate {}", String::from_utf8_lossy(key)))
        }),
        show_in_library: Rc::new(move |release, _, _| {
            library(format!("library {}", release.release_id))
        }),
        show_folder: Rc::new(move |path, _, _| {
            folder(format!("folder {}", String::from_utf8_lossy(path)))
        }),
        perform: Rc::new(move |offer, _, _| perform(format!("perform {:?}", offer.action))),
        menu_offers: Rc::new(move |_, _| CandidateActionMenu {
            offers: offers.borrow().clone(),
            is_selection: false,
        }),
    }
}

impl ImportRows {
    pub(super) async fn open() -> Self {
        let app = FakeApp::open(FakeBridgeHost::empty_device()).await;
        let percents = FakeStream::new(&app.host.line, "fixture-import-percents");
        let (stream, feed) = app.cx.update(|cx| {
            LatestStream::feed(
                percents.clone(),
                std::convert::identity,
                |error, _| panic!("{error}"),
                cx,
            )
        });
        let drawn: Rc<RefCell<Vec<Drawn>>> = Rc::default();
        let asked = Asked::default();
        let offers: Rc<RefCell<Vec<ImportCandidateActionOffer>>> = Rc::default();
        let actions = actions(&asked, &offers);
        let images =
            ImageStore::new(Arc::new(FakeImages::new(app.host.line.clone())), app.cx.executor());
        let (shown, list_actions) = (drawn.clone(), actions.clone());
        let environment: Rc<RefCell<Option<ImportListRowEnvironment<FakeImages>>>> = Rc::default();
        let given = environment.clone();
        let (input, menus) = stage::stacked(&app, move |_, window, cx| {
            let environment = given.borrow().clone();
            match environment {
                Some(environment) => {
                    column(&shown.borrow(), &environment, &list_actions, window, cx)
                }
                None => div().into_any_element(),
            }
        })
        .await;
        let made = app.cx.update(|cx| {
            ImportListRowEnvironment::new(
                GpuiWindowTheme::fixed(stage::theme(), cx),
                cx.new(|_| english()),
                images,
                stream,
                cx.new(|_| OutboxStore::new(false)),
                menus,
            )
        });
        *environment.borrow_mut() = Some(made.clone());
        let mut rows =
            Self { app, input, environment: made, actions, asked, offers, drawn, percents, feed };
        rows.redraw();
        rows
    }

    /// Draw the column again, and wait for it to settle.
    pub(super) fn redraw(&mut self) {
        self.input.visual.update(|window, _| window.refresh());
        self.app.settle().unwrap();
    }

    pub(super) fn row(&mut self, row: BridgeTriageRow) -> Entity<GpuiImportRow<FakeImages>> {
        let (environment, actions) = (self.environment.clone(), self.actions.clone());
        let view = self.app.cx.update(|cx| {
            cx.new(|cx| {
                let focus = cx.focus_handle();
                GpuiImportRow::new(environment, actions, row, false, false, focus, cx)
            })
        });
        self.drawn.borrow_mut().push(Drawn::Row(view.clone()));
        self.redraw();
        view
    }

    pub(super) fn show(
        &mut self,
        view: &Entity<GpuiImportRow<FakeImages>>,
        row: BridgeTriageRow,
        selected: bool,
    ) {
        self.app.cx.update(|cx| view.update(cx, |view, cx| view.show(row, false, selected, cx)));
        self.app.settle().unwrap();
    }

    pub(super) fn header(&mut self, group: BridgeTriageGroup, expanded: bool) {
        self.drawn.borrow_mut().push(Drawn::Header { group, expanded });
        self.redraw();
    }

    pub(super) fn invalid(&mut self, invalid: BridgeInvalidCandidate) {
        self.drawn.borrow_mut().push(Drawn::Invalid(invalid));
        self.redraw();
    }

    /// Take every item off the column.
    pub(super) fn clear(&mut self) {
        self.drawn.borrow_mut().clear();
        self.redraw();
    }

    pub(super) fn push_percent(&mut self, key: &[u8], percent: u32) {
        self.percents.owe(Ok(vec![(key.to_vec(), Some(percent))]));
        self.app.settle().unwrap();
    }

    /// What the handlers heard since the last call.
    pub(super) fn asked(&self) -> Vec<String> {
        std::mem::take(&mut self.asked.borrow_mut())
    }

    /// The accessibility nodes with `role`, in reading order, by their names.
    pub(super) fn names(&mut self, role: &str) -> Vec<String> {
        names(&mut self.input, role)
    }

    pub(super) fn finish(mut self) {
        self.clear();
        self.input.visual.update(|window, _| window.remove_window());
        drop(self.feed);
        self.app.settle().unwrap();
        self.app.finish();
    }
}

fn column(
    drawn: &[Drawn],
    environment: &ImportListRowEnvironment<FakeImages>,
    actions: &ImportListEntryActions,
    window: &mut Window,
    cx: &mut App,
) -> AnyElement {
    let items = drawn.iter().enumerate().map(|(index, item)| match item {
        Drawn::Row(view) => {
            let height = view.read(cx).height();
            let size = StyleRefinement::default().w_full().h(height);
            AnyView::from(view.clone()).cached(size).into_any_element()
        }
        Drawn::Header { group, expanded } => GpuiImportGroupHeader {
            id: ("group", index).into(),
            group: group.clone(),
            expanded: *expanded,
        }
        .element(environment, actions, window, cx),
        Drawn::Invalid(invalid) => InvalidCandidateRow {
            id: ("invalid", index).into(),
            invalid: invalid.clone(),
            selected: false,
            focus: kept_focus(("invalid-focus", index), window, cx),
        }
        .element(environment, actions, window, cx),
    });
    div().w(px(WIDTH)).flex().flex_col().children(items.collect::<Vec<_>>()).into_any_element()
}

/// A row of a folder with no draft.
pub(super) fn folder_row(key: &str) -> BridgeTriageRow {
    BridgeTriageRow {
        candidate_key: key.as_bytes().to_vec(),
        folder_name: "Release".into(),
        watched_folder_path: b"/library".to_vec(),
        actionable: true,
        placement: BridgeTriagePlacement::Pending,
        live: live(None),
        cover: None,
        import_status: None,
        metadata_provenance: None,
        reading: BridgeTriageReading::Unidentified,
    }
}

pub(super) fn live(status: Option<BridgeTriageRowStatus>) -> BridgeTriageListLiveState {
    BridgeTriageListLiveState { identifying: None, offers: Vec::new(), badge: None, status }
}

pub(super) fn line(line: BridgeTriageStateLine) -> Option<BridgeTriageRowStatus> {
    Some(BridgeTriageRowStatus::Line { line })
}

fn album(title: &str) -> BridgeAlbumLine {
    BridgeAlbumLine::TitleAndPeople {
        title: title.into(),
        artist_line: BridgeCreditLine {
            names: vec![BridgeCreditedName { name: "Artist Name".into(), join: None, link: None }],
        },
    }
}

/// A Done row of a folder whose release came from a catalog.
pub(super) fn done_imported_row() -> BridgeTriageRow {
    BridgeTriageRow {
        placement: BridgeTriagePlacement::Done,
        import_status: Some(BridgeTriageImportStatus::Complete {
            release: BridgeImportedRelease {
                release_id: "preview-release".into(),
                album_id: "preview-album".into(),
            },
        }),
        reading: BridgeTriageReading::Identified {
            album: album("Album Title Sixteen"),
            records: Vec::new(),
        },
        ..folder_row("/library/imported")
    }
}

/// A Done row of a folder whose release came from its files' tags.
pub(super) fn done_from_tags_row() -> BridgeTriageRow {
    BridgeTriageRow {
        placement: BridgeTriagePlacement::Done,
        import_status: Some(BridgeTriageImportStatus::Complete {
            release: BridgeImportedRelease {
                release_id: "preview-release-tags".into(),
                album_id: "preview-album-tags".into(),
            },
        }),
        reading: BridgeTriageReading::Prefilled { album: album("Album Title") },
        ..folder_row("/library/tags")
    }
}

/// A Found row whose draft came from its files' tags.
pub(super) fn prefilled_row() -> BridgeTriageRow {
    BridgeTriageRow {
        reading: BridgeTriageReading::Prefilled { album: album("Album Title Twelve") },
        ..folder_row("/library/tagged")
    }
}

/// The accessibility nodes of `window` with `role`, in reading order, by their names.
pub(super) fn names(window: &mut HarnessWindow, role: &str) -> Vec<String> {
    let nodes = window.read_in_order();
    let named = nodes.iter().filter(|node| node["aria"]["role"] == role);
    named.map(|node| node["aria"]["label"].as_str().unwrap_or_default().to_owned()).collect()
}
