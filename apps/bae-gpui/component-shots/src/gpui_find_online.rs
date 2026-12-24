//! The Find online pane in each of its board's states.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    BridgeCandidateCards, BridgeCandidateRuntimeSnapshot, BridgeCatalog, BridgeCatalogCandidate,
    BridgeCatalogFailure, BridgeCatalogStep, BridgeChipLook, BridgeDiscIdRow, BridgeDiscIdStep,
    BridgeFailureLines, BridgeFolderCheck, BridgeIdentifierKind, BridgeIdentifyRun,
    BridgeIdentifyState, BridgeInternalFailure, BridgeLookupFailure, BridgeLookupState,
    BridgeNeedsYouReason, BridgePressing, BridgeSearchCards, BridgeSearchHead, BridgeSearchSources,
    BridgeSearchStep, BridgeShownIdentifyState, BridgeSignals, BridgeTextSignal,
};
use bae_gpui_bae_kit_services::ImageStore;
use bae_gpui_fake_core::{FakeImages, OwedAnswers};
use bae_gpui_fixtures::pressings;
use bae_gpui_release_editing::{
    CandidateIdentifyRead, CandidateSearchRead, FindOnlineHost, FindOnlineWindow, GpuiFindOnline,
    ShownFindOnline,
};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    candidate_pane_state::{CandidatePaneState, FindOnlineSection, PaneMove},
    settings_navigation::SettingsNavigation,
    ui_store::UiStore,
};
use bae_gpui_shots_harness::Scene;
use gpui::{div, AnyElement, App, AppContext, ParentElement, Styled, Window};

use crate::{
    gpui_identifier_band::{band_window, chip, silent, value_row},
    scenes::{component, preview, ComponentDraw},
};

/// One row of the board's preview.
struct Board {
    shown: ShownFindOnline,
    section: FindOnlineSection,
    set_aside_shown: bool,
    /// Whether the surface has a draft of its own to keep.
    keeps_draft: bool,
}

fn board(state: Option<BridgeIdentifyState>, rows: Vec<BridgePressing>) -> Board {
    let has_groups = !rows.is_empty();
    let groups = if has_groups {
        vec![pressings::low_tide_hours(&["Low Tide Hours"], rows)]
    } else {
        Vec::new()
    };
    let read = state.map(|state| CandidateIdentifyRead {
        runtime: Ok(BridgeCandidateRuntimeSnapshot {
            identify_state: BridgeShownIdentifyState::State { state },
            has_groups,
        }),
        cards: Ok(BridgeCandidateCards { groups }),
        search: CandidateSearchRead {
            head: Ok(BridgeSearchHead { typed: None, signals: None }),
            sources: Ok(BridgeSearchSources { sources: Vec::new() }),
            cards: Ok(BridgeSearchCards { groups: Vec::new() }),
        },
    });
    Board {
        shown: ShownFindOnline {
            read,
            enabled: true,
            has_source: true,
            ..ShownFindOnline::default()
        },
        section: FindOnlineSection::Automatic,
        set_aside_shown: false,
        keeps_draft: false,
    }
}

impl Board {
    fn discogs_bar(mut self) -> Self {
        self.shown.shows_discogs_bar = true;
        self
    }

    fn needs_you(mut self, reason: BridgeNeedsYouReason) -> Self {
        self.shown.needs_you = Some(reason);
        self
    }

    fn keeps_draft(mut self) -> Self {
        self.keeps_draft = true;
        self
    }

    fn search_open(mut self) -> Self {
        self.section = FindOnlineSection::Search;
        self
    }
}

/// The folder's Disc ID and barcode in `look`, its title searched, and the catalog numbers
/// it offers.
fn stated(look: BridgeChipLook) -> BridgeIdentifyRun {
    let mut run = silent();
    run.disc_id = BridgeDiscIdStep::Read {
        discs: vec![BridgeDiscIdRow {
            disc_id: "Xx0Yy1Zz2Aa3Bb4Cc5Dd6Ee7-".into(),
            lookup: BridgeLookupState::NoMatch,
            chip: chip(look),
        }],
    };
    run.barcode =
        bae_gpui_bae_kit::BridgeBarcodeStep::Rows { rows: vec![value_row("0123456789012", look)] };
    run.search = BridgeSearchStep::Searched {
        album: "Album Title One".into(),
        artist: "Artist Name".into(),
        chip: chip(BridgeChipLook::On),
    };
    run.catalog = offered_numbers();
    run
}

fn offered_numbers() -> BridgeCatalogStep {
    BridgeCatalogStep::Numbers {
        rows: Vec::new(),
        candidates: ["LC 6006", "BN-4055"]
            .map(|value| BridgeCatalogCandidate { value: value.into() })
            .to_vec(),
        candidate_count: 2,
    }
}

fn without_offered(mut run: BridgeIdentifyRun) -> BridgeIdentifyRun {
    run.catalog = silent().catalog;
    run.found_kinds = vec![BridgeIdentifierKind::DiscId, BridgeIdentifierKind::Barcode];
    run
}

fn found(run: BridgeIdentifyRun, narrowed_out_count: u32) -> BridgeIdentifyState {
    BridgeIdentifyState::Found {
        run: Some(run),
        track_count: 9,
        narrowed_out_count,
        folder_check: None,
        offers_shared_album: false,
    }
}

fn nothing_found() -> BridgeIdentifyState {
    BridgeIdentifyState::NotFoundAnywhere { run: Some(stated(BridgeChipLook::On)) }
}

fn timed_out(source: BridgeCatalog) -> BridgeCatalogFailure {
    BridgeCatalogFailure { source, failure: BridgeLookupFailure::Timeout }
}

fn failed(run: Option<BridgeIdentifyRun>, all: Vec<BridgeCatalogFailure>) -> BridgeIdentifyState {
    BridgeIdentifyState::Failed {
        run,
        failure_lines: (!all.is_empty()).then(|| BridgeFailureLines {
            all,
            pick_failures: None,
            missing_searches: Vec::new(),
        }),
        narrowed_out_count: 0,
        offers_shared_album: false,
    }
}

/// The 1992 CD the folder agrees with in its Disc ID and barcode.
fn matched(listed: pressings::Listed) -> BridgePressing {
    BridgePressing { agreements: Some(pressings::agreements()), ..pressings::pressing(listed) }
}

fn first() -> BridgePressing {
    matched(pressings::cd())
}

fn set_aside() -> [BridgePressing; 3] {
    [
        matched(pressings::Listed { id: "hr-2000", ..pressings::cd() }),
        matched(pressings::Listed { id: "hr-2214", catalog: "HR-2214", ..pressings::cd() }),
        matched(pressings::Listed { id: "hrlp-1042", catalog: "HRLP-1042", ..pressings::cd() }),
    ]
}

/// The pressings table with three releases that agreement set aside.
fn narrowed(shown: bool) -> Board {
    let mut built =
        board(Some(found(without_offered(stated(BridgeChipLook::Found)), 3)), vec![first()]);
    if let Some(read) = &mut built.shown.read {
        if let Ok(cards) = &mut read.cards {
            cards.groups[0].sections[0].narrowed_out = set_aside().to_vec();
        }
    }
    built.set_aside_shown = shown;
    built
}

fn artwork_read() -> Board {
    let mut built = board(Some(nothing_found()), Vec::new()).search_open();
    if let Some(read) = &mut built.shown.read {
        read.search.head = Ok(BridgeSearchHead {
            typed: None,
            signals: Some(BridgeSignals {
                text: BridgeTextSignal::Scanning { catalogs: Vec::new(), free_text: Vec::new() },
            }),
        });
    }
    built
}

macro_rules! scene {
    ($name:literal, $board:expr) => {
        component(concat!("gpui.component.find-online.", $name), |window, cx| {
            draw(concat!("find-online-", $name), || $board, window, cx)
        })
    };
}

pub(super) const SCENES: [Scene<ComponentDraw>; 22] = [
    scene!("default", board(Some(nothing_found()), Vec::new()).discogs_bar()),
    scene!("no-discogs-bar", board(Some(nothing_found()), Vec::new())),
    scene!("not-started", board(Some(BridgeIdentifyState::Idle), Vec::new()).discogs_bar()),
    scene!(
        "found",
        board(
            Some(found(without_offered(stated(BridgeChipLook::Found)), 0)),
            vec![first(), set_aside()[0].clone()]
        )
        .discogs_bar()
    ),
    scene!(
        "working",
        board(
            Some(BridgeIdentifyState::Triangulating {
                run: stated(BridgeChipLook::On),
                narrowed_out_count: 0,
            }),
            Vec::new()
        )
        .discogs_bar()
    ),
    scene!(
        "failed",
        board(Some(failed(Some(stated(BridgeChipLook::On)), Vec::new())), Vec::new()).discogs_bar()
    ),
    scene!(
        "sentence",
        board(Some(nothing_found()), Vec::new())
            .discogs_bar()
            .needs_you(BridgeNeedsYouReason::NotFound)
    ),
    scene!(
        "nothing-found-an-answer",
        board(Some(nothing_found()), Vec::new())
            .discogs_bar()
            .needs_you(BridgeNeedsYouReason::NotFound)
            .keeps_draft()
    ),
    scene!("queued", {
        let mut built = board(Some(BridgeIdentifyState::Idle), Vec::new()).discogs_bar();
        if let Some(read) = &mut built.shown.read {
            if let Ok(runtime) = &mut read.runtime {
                runtime.identify_state = BridgeShownIdentifyState::Queued;
            }
        }
        built
    }),
    scene!(
        "no-signals",
        board(Some(BridgeIdentifyState::ManualOnly { track_count: 9, run: None }), Vec::new())
    ),
    scene!("awaiting-a-catalog-number", {
        let mut run = silent();
        run.catalog = offered_numbers();
        board(Some(BridgeIdentifyState::ManualOnly { track_count: 9, run: Some(run) }), Vec::new())
    }),
    scene!("failure-lines", {
        let mut run = silent();
        run.search = stated(BridgeChipLook::On).search;
        let all = vec![timed_out(BridgeCatalog::Discogs), timed_out(BridgeCatalog::MusicBrainz)];
        board(Some(failed(Some(run), all)), Vec::new())
    }),
    scene!(
        "failure-lines-no-band",
        board(Some(failed(None, vec![timed_out(BridgeCatalog::Discogs)])), Vec::new())
    ),
    scene!(
        "error",
        board(
            Some(BridgeIdentifyState::Error {
                failure: BridgeInternalFailure {
                    detail: "checking the library: the store is locked".into(),
                },
            }),
            Vec::new()
        )
    ),
    scene!("unread", board(None, Vec::new())),
    scene!("collapsed-nothing-found", board(Some(nothing_found()), Vec::new()).search_open()),
    scene!(
        "collapsed-no-signals",
        board(Some(BridgeIdentifyState::ManualOnly { track_count: 9, run: None }), Vec::new())
            .search_open()
    ),
    scene!("set-aside-closed", narrowed(false)),
    scene!("set-aside-shown", narrowed(true)),
    scene!("sole-match-no-tracks", {
        let mut state = found(without_offered(stated(BridgeChipLook::Found)), 0);
        if let BridgeIdentifyState::Found { folder_check, .. } = &mut state {
            *folder_check = Some(BridgeFolderCheck::SourceTracksUnknown);
        }
        board(Some(state), vec![first()])
    }),
    scene!(
        "sole-match-being-read",
        board(
            Some(found(without_offered(stated(BridgeChipLook::Found)), 0)),
            vec![BridgePressing { pick_being_read: true, chosen: true, ..first() }]
        )
    ),
    scene!("search-reading-artwork", artwork_read()),
];

fn draw(key: &'static str, build: fn() -> Board, window: &mut Window, cx: &mut App) -> AnyElement {
    let parts = band_window(window, cx);
    let view = window.use_keyed_state(key, cx, |window, cx| {
        let Board { shown, section, set_aside_shown, keeps_draft } = build();
        let pane = cx.new(|_| CandidatePaneState::default());
        pane.update(cx, |pane, cx| {
            pane.move_pane(PaneMove::Open(section), cx);
            pane.show_set_aside(set_aside_shown, cx);
        });
        let alert = cx.new(AppErrorAlert::new);
        let window_parts = FindOnlineWindow {
            images: ImageStore::new(
                Arc::new(FakeImages::new(OwedAnswers::default())),
                cx.background_executor().clone(),
            ),
            strings: parts.strings,
            theme: parts.theme,
            stack: parts.stack,
            navigation: cx.new(|_| SettingsNavigation::default()),
            ui: cx.new(|cx| UiStore::new(alert, cx)),
        };
        GpuiFindOnline::new(pane, host(keeps_draft), window_parts, shown, window, cx)
    });
    preview(div().w_full().child(view))
}

/// A host whose controls go nowhere, as a shot takes no press.
fn host(keeps_draft: bool) -> FindOnlineHost {
    FindOnlineHost {
        back: Some(Rc::new(|_, _| {})),
        cancel_identification: Some(Rc::new(|_, _| {})),
        keep_own_draft: keeps_draft.then(|| Rc::new(|_: &mut Window, _: &mut App| {}) as _),
        link_shared_album: Some(Rc::new(|_, _| {})),
        open_settings: Rc::new(|_, _| {}),
        call: Rc::new(|_, _, _| {}),
        pick: Rc::new(|_, _, _| {}),
        open_link: Rc::new(|_, _, _| {}),
    }
}
