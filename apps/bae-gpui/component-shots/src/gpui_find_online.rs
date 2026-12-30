//! The Find online pane in each of its board's states.

use std::rc::Rc;

use bae_gpui_bae_kit::{
    theme::ThemeRadius, BridgeAgreements, BridgeArtworkImageNumber, BridgeCandidateCards,
    BridgeCandidateRuntimeSnapshot, BridgeCatalog, BridgeCatalogCandidate, BridgeCatalogFailure,
    BridgeCatalogStep, BridgeChipLook, BridgeCoverFailure, BridgeCoverImageSource,
    BridgeCoverImageType, BridgeCoverLabel, BridgeDiscIdRow, BridgeDiscIdStep, BridgeError,
    BridgeErrorCategory, BridgeFailureLines, BridgeFolderCheck, BridgeIdentifierKind,
    BridgeIdentifyRun, BridgeIdentifyState, BridgeInternalFailure, BridgeLookupFailure,
    BridgeLookupState, BridgeMedium, BridgeNeedsYouReason, BridgePaneCommand, BridgePaneFailure,
    BridgePressing, BridgeRegion, BridgeReleaseArea, BridgeRemoteCover, BridgeRemoteImageSet,
    BridgeSearchCards, BridgeSearchHead, BridgeSearchSources, BridgeSearchStep,
    BridgeShownIdentifyState, BridgeSignals, BridgeTextSignal,
};
use bae_gpui_bae_kit_views::view_work_counter::ViewWorkCounter;
use bae_gpui_fake_core::FakeImages;
use bae_gpui_fixtures::pressings;
use bae_gpui_release_editing::{
    CandidateActions, CandidateIdentifyRead, CandidateSearchRead, FindOnlineHost, FindOnlineWindow,
    GpuiFindOnline, GpuiReleaseCard, ShownFindOnline, FIND_ONLINE_HEIGHT,
};
use bae_gpui_services::{
    app_error_alert::AppErrorAlert,
    candidate_pane_state::{CandidatePaneState, FindOnlineSection, PaneMove},
    settings_navigation::SettingsNavigation,
    ui_store::UiStore,
};
use bae_gpui_shots_harness::{BaeShotLook, Scene};
use gpui::{
    div, prelude::FluentBuilder as _, AnyElement, AnyView, App, AppContext, Context, Entity,
    IntoElement, ParentElement, Pixels, Render, Styled, Window,
};

use crate::{
    gpui_cover_tile::Pictures,
    gpui_identifier_band::{band_window, chip, silent, value_row},
    scenes::{component, preview, ComponentDraw},
};

/// One row of the board's preview.
struct Board {
    shown: ShownFindOnline,
    section: FindOnlineSection,
    set_aside_shown: bool,
    /// Whether the surface has a draft of its own to keep.
    /// Whether the pane's host answers for an import folder.
    candidate: bool,
    /// The height the preview gives the pane, for a row that states one.
    height: Option<Pixels>,
}

/// The album's cover, whose picture the fake library answers with the board's.
fn cover() -> BridgeRemoteCover {
    BridgeRemoteCover {
        image: BridgeRemoteImageSet { url: "front".into(), downscaled: Vec::new() },
        source_name: "Cover Art Archive".into(),
        label: BridgeCoverLabel::Lead {
            release_group: false,
            picture_type: BridgeCoverImageType::Front,
        },
    }
}

/// The library's refusal of a command or a read, with its cause.
fn library_refusal() -> BridgeError {
    BridgeError::diagnostic(BridgeErrorCategory::Database, "the store is locked")
}

fn board(state: Option<BridgeIdentifyState>, rows: Vec<BridgePressing>) -> Board {
    let has_groups = !rows.is_empty();
    let groups = if has_groups {
        let mut group = pressings::low_tide_hours(&["Low Tide Hours"], rows);
        group.cover_art = Some(cover());
        vec![group]
    } else {
        Vec::new()
    };
    let read = state.map(|state| CandidateIdentifyRead {
        runtime: Ok(BridgeCandidateRuntimeSnapshot {
            identify_state: BridgeShownIdentifyState::State { state },
            has_groups,
            musicbrainz_busy: false,
        }),
        cards: Ok(BridgeCandidateCards { groups }),
        search: CandidateSearchRead {
            head: Ok(BridgeSearchHead { typed: None, signals: None, artwork_image: None }),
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
        candidate: true,
        height: None,
    }
}

impl Board {
    fn discogs_bar(mut self) -> Self {
        self.shown.shows_discogs_bar = true;
        self
    }

    /// A change to what identification looks up that the library refused.
    fn command_failed(mut self) -> Self {
        self.shown.pane_failure = Some(BridgePaneFailure {
            command: BridgePaneCommand::ChangeLookups,
            error: library_refusal(),
        });
        self
    }

    fn matches_failed(mut self) -> Self {
        if let Some(read) = &mut self.shown.read {
            read.cards = Err(library_refusal());
        }
        self
    }

    fn run_state_failed(mut self) -> Self {
        if let Some(read) = &mut self.shown.read {
            read.runtime = Err(library_refusal());
        }
        self
    }

    fn search_failed(mut self) -> Self {
        if let Some(read) = &mut self.shown.read {
            read.search.cards = Err(library_refusal());
        }
        self
    }

    fn needs_you(mut self, reason: BridgeNeedsYouReason) -> Self {
        self.shown.needs_you = Some(reason);
        self
    }

    /// A pane that offers no answer about the folder.
    fn unanswerable(mut self) -> Self {
        self.candidate = false;
        self
    }

    /// At the height the app gives the pane in an editor.
    fn in_the_editor(mut self) -> Self {
        self.height = Some(FIND_ONLINE_HEIGHT);
        self
    }

    /// While MusicBrainz keeps the run waiting by turning everyone away.
    fn musicbrainz_busy(mut self) -> Self {
        if let Some(read) = &mut self.shown.read {
            if let Ok(runtime) = &mut read.runtime {
                runtime.musicbrainz_busy = true;
            }
        }
        self
    }

    fn search_open(mut self) -> Self {
        self.section = FindOnlineSection::Search;
        self
    }
}

/// The folder's Disc ID and barcode, its title searched, and the catalog numbers it offers.
fn stated() -> BridgeIdentifyRun {
    let look = BridgeChipLook::On;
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
    run
}

fn found(mut run: BridgeIdentifyRun, narrowed_out_count: u32) -> BridgeIdentifyState {
    run.found_kinds = vec![BridgeIdentifierKind::DiscId, BridgeIdentifierKind::Barcode];
    BridgeIdentifyState::Found {
        run: Some(run),
        track_count: 9,
        narrowed_out_count,
        folder_check: None,
        offers_shared_album: false,
        cover_failure: None,
    }
}

/// A sole match whose pick's cover could not be fetched.
fn cover_failed(failure: BridgeCoverFailure) -> Board {
    let mut state = found(without_offered(stated()), 0);
    if let BridgeIdentifyState::Found { cover_failure, .. } = &mut state {
        *cover_failure = Some(failure);
    }
    board(Some(state), vec![first()])
}

fn nothing_found() -> BridgeIdentifyState {
    BridgeIdentifyState::NotFoundAnywhere { run: Some(stated()) }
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

/// The 1992 CD, which the folder agrees with in its Disc ID and barcode.
fn first() -> BridgePressing {
    agreeing(pressings::cd(), true, true)
}

fn set_aside() -> [BridgePressing; 3] {
    let europe = pressings::Listed {
        id: "hr-1042-eu",
        area: Some(BridgeReleaseArea::Region { region: BridgeRegion::Europe }),
        ..pressings::cd()
    };
    let japan = pressings::Listed {
        id: "hr-2214",
        year: Some(1993),
        catalog: "HR-2214",
        area: Some(BridgeReleaseArea::Country { code: "JP".into() }),
        ..pressings::cd()
    };
    let reissue = pressings::Listed {
        id: "hrlp-1042",
        year: Some(2014),
        catalog: "HRLP-1042",
        medium: BridgeMedium::Vinyl,
        ..pressings::cd()
    };
    [agreeing(europe, false, true), agreeing(japan, true, false), agreeing(reissue, false, true)]
}

/// A pressing the folder agrees with in its Disc ID, its barcode or neither.
fn agreeing(listed: pressings::Listed, disc_id: bool, barcode: bool) -> BridgePressing {
    let agreements = BridgeAgreements { disc_id, barcode, ..pressings::agrees_in_nothing(None) };
    BridgePressing { agreements: Some(agreements), ..pressings::pressing(listed) }
}

/// The pressings table with three releases that agreement set aside.
fn narrowed(shown: bool) -> Board {
    let mut built = board(Some(found(without_offered(stated()), 3)), vec![first()]);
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
            artwork_image: Some(BridgeArtworkImageNumber { position: 3, total: 9 }),
        });
    }
    built
}

pub(super) const SCENES: [Scene<ComponentDraw>; 30] = [
    component("gpui.component.find-online.default", |window, cx| {
        draw(
            "find-online-default",
            || board(Some(nothing_found()), Vec::new()).discogs_bar(),
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.command-failed", |window, cx| {
        draw(
            "find-online-command-failed",
            || board(Some(nothing_found()), Vec::new()).discogs_bar().command_failed(),
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.no-discogs-bar", |window, cx| {
        draw("find-online-no-discogs-bar", || board(Some(nothing_found()), Vec::new()), window, cx)
    }),
    component("gpui.component.find-online.not-started", |window, cx| {
        draw(
            "find-online-not-started",
            || board(Some(BridgeIdentifyState::Idle), Vec::new()).discogs_bar(),
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.found", |window, cx| {
        draw(
            "find-online-found",
            || board(Some(found(stated(), 0)), vec![first(), set_aside()[0].clone()]).discogs_bar(),
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.working", |window, cx| {
        draw(
            "find-online-working",
            || {
                board(
                    Some(BridgeIdentifyState::Triangulating {
                        run: stated(),
                        narrowed_out_count: 0,
                    }),
                    Vec::new(),
                )
                .discogs_bar()
            },
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.musicbrainz-busy", |window, cx| {
        draw(
            "find-online-musicbrainz-busy",
            || {
                board(
                    Some(BridgeIdentifyState::Triangulating {
                        run: stated(),
                        narrowed_out_count: 0,
                    }),
                    Vec::new(),
                )
                .discogs_bar()
                .musicbrainz_busy()
            },
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.failed", |window, cx| {
        draw(
            "find-online-failed",
            || board(Some(failed(Some(stated()), Vec::new())), Vec::new()).discogs_bar(),
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.sentence", |window, cx| {
        draw(
            "find-online-sentence",
            || {
                board(Some(nothing_found()), Vec::new())
                    .discogs_bar()
                    .needs_you(BridgeNeedsYouReason::NotFound)
                    .unanswerable()
            },
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.nothing-found-an-answer", |window, cx| {
        draw(
            "find-online-nothing-found-an-answer",
            || {
                board(Some(nothing_found()), Vec::new())
                    .discogs_bar()
                    .needs_you(BridgeNeedsYouReason::NotFound)
            },
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.queued", |window, cx| {
        draw(
            "find-online-queued",
            || {
                let mut built = board(Some(BridgeIdentifyState::Idle), Vec::new()).discogs_bar();
                if let Some(read) = &mut built.shown.read {
                    if let Ok(runtime) = &mut read.runtime {
                        runtime.identify_state = BridgeShownIdentifyState::Queued;
                    }
                }
                built
            },
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.no-signals", |window, cx| {
        draw(
            "find-online-no-signals",
            || {
                board(
                    Some(BridgeIdentifyState::ManualOnly { track_count: 9, run: None }),
                    Vec::new(),
                )
            },
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.awaiting-a-catalog-number", |window, cx| {
        draw(
            "find-online-awaiting-a-catalog-number",
            || {
                let mut run = silent();
                run.catalog = offered_numbers();
                board(
                    Some(BridgeIdentifyState::ManualOnly { track_count: 9, run: Some(run) }),
                    Vec::new(),
                )
            },
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.failure-lines", |window, cx| {
        draw(
            "find-online-failure-lines",
            || {
                let mut run = silent();
                run.search = stated().search;
                let all =
                    vec![timed_out(BridgeCatalog::Discogs), timed_out(BridgeCatalog::MusicBrainz)];
                board(Some(failed(Some(run), all)), Vec::new())
            },
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.failure-lines-no-band", |window, cx| {
        draw(
            "find-online-failure-lines-no-band",
            || board(Some(failed(None, vec![timed_out(BridgeCatalog::Discogs)])), Vec::new()),
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.error", |window, cx| {
        draw(
            "find-online-error",
            || {
                board(
                    Some(BridgeIdentifyState::Error {
                        failure: BridgeInternalFailure {
                            detail: "checking the library: the store is locked".into(),
                        },
                    }),
                    Vec::new(),
                )
            },
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.unread", |window, cx| {
        draw("find-online-unread", || board(None, Vec::new()), window, cx)
    }),
    component("gpui.component.find-online.collapsed-nothing-found", |window, cx| {
        draw(
            "find-online-collapsed-nothing-found",
            || board(Some(nothing_found()), Vec::new()).search_open(),
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.collapsed-no-signals", |window, cx| {
        draw(
            "find-online-collapsed-no-signals",
            || {
                board(
                    Some(BridgeIdentifyState::ManualOnly { track_count: 9, run: None }),
                    Vec::new(),
                )
                .search_open()
            },
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.set-aside-closed", |window, cx| {
        draw("find-online-set-aside-closed", || narrowed(false), window, cx)
    }),
    component("gpui.component.find-online.set-aside-shown", |window, cx| {
        draw("find-online-set-aside-shown", || narrowed(true), window, cx)
    }),
    component("gpui.component.find-online.cover-failed", |window, cx| {
        draw(
            "find-online-cover-failed",
            || {
                cover_failed(BridgeCoverFailure::Lookup {
                    failure: timed_out(BridgeCatalog::MusicBrainz),
                })
            },
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.cover-not-kept", |window, cx| {
        draw(
            "find-online-cover-not-kept",
            || {
                cover_failed(BridgeCoverFailure::Other {
                    error: BridgeError::Diagnostic {
                        category: BridgeErrorCategory::Database,
                        detail: "the library is locked".into(),
                        fields: Vec::new(),
                    },
                })
            },
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.sole-match-no-tracks", |window, cx| {
        draw(
            "find-online-sole-match-no-tracks",
            || {
                let mut state = found(without_offered(stated()), 0);
                if let BridgeIdentifyState::Found { folder_check, .. } = &mut state {
                    *folder_check = Some(BridgeFolderCheck::SourceTracksUnknown);
                }
                board(Some(state), vec![first()])
            },
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.sole-match-being-read", |window, cx| {
        draw(
            "find-online-sole-match-being-read",
            || {
                board(
                    Some(found(without_offered(stated()), 0)),
                    vec![BridgePressing { pick_being_read: true, chosen: true, ..first() }],
                )
            },
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.search-reading-artwork", |window, cx| {
        draw("find-online-search-reading-artwork", artwork_read, window, cx)
    }),
    component("gpui.component.find-online.matches-failed", |window, cx| {
        draw(
            "find-online-matches-failed",
            || board(Some(found(stated(), 0)), vec![first()]).matches_failed(),
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.run-state-failed", |window, cx| {
        draw(
            "find-online-run-state-failed",
            || board(Some(nothing_found()), Vec::new()).run_state_failed(),
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.search-failed", |window, cx| {
        draw(
            "find-online-search-failed",
            || board(Some(nothing_found()), Vec::new()).search_open().search_failed(),
            window,
            cx,
        )
    }),
    component("gpui.component.find-online.in-the-editor", |window, cx| {
        draw(
            "find-online-in-the-editor",
            || board(Some(nothing_found()), Vec::new()).discogs_bar().in_the_editor(),
            window,
            cx,
        )
    }),
];

fn draw(key: &'static str, build: fn() -> Board, window: &mut Window, cx: &mut App) -> AnyElement {
    let view = pane(key, build, window, cx);
    let surface = BaeShotLook::theme().surfaces().surface;
    let room = div().w_full().when_some(build().height, |room, height| room.h(height));
    preview(room.overflow_hidden().rounded(ThemeRadius::CARD).bg(surface).child(view))
}

/// The search of a saved release as its editor shows it: nothing found, the release's Disc ID,
/// title and catalog number, and no folder to keep a draft of or link to an album.
pub(super) fn release_search(window: &mut Window, cx: &mut App) -> AnyView {
    let build = || {
        let look = BridgeChipLook::On;
        let mut run = silent();
        run.disc_id = BridgeDiscIdStep::Read {
            discs: vec![BridgeDiscIdRow {
                disc_id: "Xx0Yy1Zz2Aa3Bb4Cc5Dd6Ee7-".into(),
                lookup: BridgeLookupState::NoMatch,
                chip: chip(look),
            }],
        };
        run.search = BridgeSearchStep::Searched {
            album: "Northbound".into(),
            artist: "Mara Quill".into(),
            chip: chip(look),
        };
        run.catalog = BridgeCatalogStep::Numbers {
            rows: Vec::new(),
            candidates: vec![BridgeCatalogCandidate { value: "HR-0412".into() }],
            candidate_count: 1,
        };
        board(Some(BridgeIdentifyState::NotFoundAnywhere { run: Some(run) }), Vec::new())
            .unanswerable()
    };
    let view = pane("release-editor-search", build, window, cx);
    AnyView::from(
        window.use_keyed_state("release-editor-search-pane", cx, |_, _| SearchPane { view }),
    )
}

/// The pane at the height the app gives it in an editor.
struct SearchPane {
    view: Entity<GpuiFindOnline<FakeImages>>,
}

impl Render for SearchPane {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        ViewWorkCounter::render(window, cx);
        div().w_full().h(FIND_ONLINE_HEIGHT).child(self.view.clone())
    }
}

fn pane(
    key: &'static str,
    build: fn() -> Board,
    window: &mut Window,
    cx: &mut App,
) -> Entity<GpuiFindOnline<FakeImages>> {
    let parts = band_window(window, cx);
    window.use_keyed_state(key, cx, |window, cx| {
        let Board { shown, section, set_aside_shown, candidate, height: _ } = build();
        let pane = cx.new(|_| CandidatePaneState::default());
        pane.update(cx, |pane, cx| {
            pane.move_pane(PaneMove::Open(section), cx);
            pane.show_set_aside(set_aside_shown, cx);
        });
        let alert = cx.new(AppErrorAlert::new);
        let pictures = Pictures::install(cx);
        let art = GpuiReleaseCard::artwork(BaeShotLook::theme());
        let content = BridgeCoverImageSource::Remote { image: cover().image }.into();
        pictures.answer(&content, "Low Tide Hours", art, window);
        let window_parts = FindOnlineWindow::new(
            pictures.images(),
            parts.strings,
            parts.theme,
            parts.stack,
            cx.new(|_| SettingsNavigation::default()),
            cx.new(|cx| UiStore::new(alert, cx)),
        );
        GpuiFindOnline::new(pane, host(candidate), window_parts, shown, window, cx)
    })
}

/// A host whose controls go nowhere, as a shot takes no press.
fn host(candidate: bool) -> FindOnlineHost {
    FindOnlineHost {
        back: Some(Rc::new(|_, _| {})),
        candidate: candidate.then(|| CandidateActions {
            cancel_identification: Rc::new(|_, _| {}),
            keep_own_draft: Rc::new(|_, _| {}),
            link_shared_album: Rc::new(|_, _| {}),
            retry_cover: Rc::new(|_, _| {}),
        }),
        open_settings: Rc::new(|_, _| {}),
        call: Rc::new(|_, _, _| {}),
        pick: Rc::new(|_, _, _| {}),
        open_link: Rc::new(|_, _, _| {}),
    }
}
