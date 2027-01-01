//! The Import section in the main window, in each state its boards draw.

use bae_gpui_app_host::SceneHands;
use bae_gpui_bae_kit::{BridgeCandidateAction, BridgeSelectionActionProgress};
use bae_gpui_bae_kit_views::GpuiMenu;
use bae_gpui_fake_core::{FakeBridgeHost, FakeCandidate, FakeLibrary};
use bae_gpui_fixtures::{
    import::{self as fixture, Folder, FoundList, Matches, Northbound},
    main_window,
    settings::kept_library,
};
use bae_gpui_shot_staging::MainWindowStage;
use bae_gpui_shots_harness::{BoardSize, CapturedShot, Scene, ShotRenderer};

use crate::{shot, Draw};

pub(super) const SCENES: [Scene<Draw>; 30] = [
    shot("gpui.import.folder.found", found),
    shot("gpui.import.folder.identified", identified),
    shot("gpui.import.folder.audio-left-out", audio_left_out),
    shot("gpui.import.folder.importing", importing),
    shot("gpui.import.folder.already-in-library", already_in_library),
    shot("gpui.import.folder.nothing-read", nothing_read),
    shot("gpui.import.folder.cue-sheets", cue_sheets),
    shot("gpui.import.folder.imported", imported),
    shot("gpui.import.folder.skipped", skipped),
    shot("gpui.import.folder.queued", queued),
    // The narrow boards state the states of the wide ones in a window 900 points wide.
    shot("gpui.import.narrow.folder", identified),
    shot("gpui.import.narrow.several", several),
    shot("gpui.import.several", several),
    shot("gpui.import.several.identifying", several_identifying),
    shot("gpui.import.several.kept-here", several_kept_here),
    shot("gpui.import.identify.search", search),
    shot("gpui.import.identify.search-musicbrainz-busy", search_musicbrainz_busy),
    shot("gpui.import.identify.automatic", automatic),
    shot("gpui.import.identify.musicbrainz-busy", identify_musicbrainz_busy),
    shot("gpui.import.identify.long-catalog", long_catalog),
    shot("gpui.import.identify.searching", searching),
    shot("gpui.import.identify.lookup-failed", lookup_failed),
    shot("gpui.import.identify.records-differ", records_differ),
    shot("gpui.import.identify.no-discogs-key", no_discogs_key),
    shot("gpui.import.lightbox", lightbox),
    shot("gpui.import.lightbox.loading", lightbox_loading),
    shot("gpui.import.lightbox.failed", lightbox_failed),
    shot("gpui.import.list.empty", list_empty),
    shot("gpui.import.list.failed", list_failed),
    shot("gpui.import.list.folder-not-watched", folder_not_watched),
];

/// The Import section over `library`, after `act` did what the scene shows.
fn section(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    library: FakeLibrary,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    window(renderer, name, board, library, |hands| {
        hands.press("Import")?;
        act(hands)
    })
}

/// The main window over `library`, after `act` did what the scene shows.
fn window(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    library: FakeLibrary,
    act: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    let host = FakeBridgeHost::with_library(library);
    MainWindowStage { host, open_album: None, active: true }.capture(renderer, name, board, act)
}

/// Has identification and Northbound's import get as far as the boards show.
fn progress(hands: &mut SceneHands<'_>) -> gpui::Result<()> {
    fixture::publish_progress(hands.host);
    hands.settle()
}

/// A folder that a scene opens from the Found list by pressing its row.
struct Opened {
    northbound: Northbound,
    list: FoundList,
    folder: Folder,
    candidate: FakeCandidate,
    row: &'static str,
}

impl Opened {
    /// A folder of the Found list as most boards draw it, beside Northbound's running import.
    fn beside_import(folder: Folder, candidate: FakeCandidate, row: &'static str) -> Self {
        let (northbound, list) = (Northbound::Importing, FoundList::Matches);
        Self { northbound, list, folder, candidate, row }
    }

    /// Northbound identified, on the draft that `candidate` reads.
    fn northbound(candidate: FakeCandidate) -> Self {
        let (northbound, list) = (Northbound::Identified, FoundList::Matches);
        Self { northbound, list, folder: Folder::Northbound, candidate, row: "Northbound" }
    }

    /// The pane of the folder, after `then` did what the scene shows over it, in the library
    /// that `change` made of the board's.
    fn capture(
        self,
        renderer: &ShotRenderer,
        name: &str,
        board: BoardSize,
        change: impl FnOnce(&mut FakeLibrary),
        then: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
    ) -> gpui::Result<CapturedShot> {
        let Self { northbound, list, folder, candidate, row } = self;
        let mut library = fixture::open_folder(northbound, list, folder, candidate);
        change(&mut library);
        section(renderer, name, board, library, |hands| {
            progress(hands)?;
            hands.press(row)?;
            then(hands)
        })
    }

    /// [`Self::capture`] of the pane as it opens.
    fn draw(
        self,
        renderer: &ShotRenderer,
        name: &str,
        board: BoardSize,
    ) -> gpui::Result<CapturedShot> {
        self.capture(renderer, name, board, |_| (), |_| Ok(()))
    }
}

fn found(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let library = fixture::found(Northbound::Importing, FoundList::Matches);
    section(renderer, name, board, library, progress)
}

fn identified(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let candidate = fixture::northbound(Northbound::Identified, false);
    Opened::northbound(candidate).draw(renderer, name, board)
}

fn audio_left_out(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let candidate = fixture::northbound(Northbound::Identified, true);
    Opened::northbound(candidate).draw(renderer, name, board)
}

fn importing(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let candidate = fixture::northbound(Northbound::Importing, false);
    let row = "Northbound";
    Opened::beside_import(Folder::Northbound, candidate, row).draw(renderer, name, board)
}

fn queued(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let candidate = fixture::long_weekend_queued();
    let row = "Long Weekend";
    Opened::beside_import(Folder::LongWeekend, candidate, row).draw(renderer, name, board)
}

fn already_in_library(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let candidate = fixture::low_tide_hours_in_library();
    let row = "Low Tide Hours";
    let opened = Opened::beside_import(Folder::LowTideHours, candidate, row);
    Opened { list: FoundList::LowTideHoursOpen, ..opened }.draw(renderer, name, board)
}

fn nothing_read(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let row = "2024-rips/untitled 07";
    Opened::beside_import(Folder::Untitled, fixture::untitled(), row).draw(renderer, name, board)
}

fn cue_sheets(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let candidate = fixture::field_recordings();
    let row = "Field Recordings";
    Opened::beside_import(Folder::FieldRecordings, candidate, row).draw(renderer, name, board)
}

fn imported(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    section(renderer, name, board, fixture::imported(), |hands| {
        hands.press("Imported, 4")?;
        hands.press("Northbound")?;
        fixture::publish_upload(hands.host);
        hands.settle()
    })
}

fn skipped(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    section(renderer, name, board, fixture::skipped(), |hands| {
        hands.press("Skipped, 2")?;
        hands.press("Harbor Waltz")
    })
}

/// Selects the five folders one after another, the rows named `rows`, the first alone and the
/// rest added.
fn select(hands: &mut SceneHands<'_>, rows: [&str; 5]) -> gpui::Result<()> {
    let [first, rest @ ..] = rows;
    hands.press(first)?;
    rest.into_iter().try_for_each(|row| hands.press_adding(row))
}

fn several(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    several_of(renderer, name, board, several_matches())
}

/// [`several`] in a library that this computer keeps.
fn several_kept_here(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let mut library = several_matches();
    kept_library::keep_on(None, &mut library);
    several_of(renderer, name, board, library)
}

/// A library whose import list offers what it can do with several folders.
fn several_matches() -> FakeLibrary {
    use BridgeCandidateAction as Action;
    let offers = fixture::selection_offers(&[
        (Action::Import, 3),
        (Action::CancelImport, 1),
        (Action::Combine, 0),
        (Action::CancelIdentification, 1),
        (Action::ResetToFileMetadata, 3),
        (Action::ClearMetadata, 3),
        (Action::Skip, 4),
        (Action::RevealFolder, 5),
    ]);
    fixture::several(FoundList::Matches, offers, None)
}

/// The Import section of `library` with several folders selected.
fn several_of(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    library: FakeLibrary,
) -> gpui::Result<CapturedShot> {
    section(renderer, name, board, library, |hands| {
        progress(hands)?;
        select(
            hands,
            ["Low Tide Hours", "Copper Sky", "Small Hours", "Winter Kitchen", "Long Weekend"],
        )
    })
}

fn several_identifying(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    use BridgeCandidateAction as Action;
    let offers = fixture::selection_offers(&[
        (Action::Import, 3),
        (Action::Combine, 5),
        (Action::Identify, 3),
        (Action::CancelIdentification, 2),
        (Action::ResetToFileMetadata, 3),
        (Action::ClearMetadata, 3),
        (Action::Skip, 5),
        (Action::RevealFolder, 5),
    ]);
    let progress_at = BridgeSelectionActionProgress { completed: 2, total: 5, fraction: Some(0.4) };
    let library = fixture::several(FoundList::Identifying, offers, Some(progress_at));
    section(renderer, name, board, library, |hands| {
        progress(hands)?;
        select(
            hands,
            ["Low Tide Hours", "Copper Sky", "Small Hours", "Winter Kitchen", "Long Weekend"],
        )?;
        // core does not answer the action until after the capture, so it stays running.
        hands.host.line.hold("run_selection_action");
        hands.press("Identify selected")
    })
}

/// Low Tide Hours on Find online, after its run found what `matches` states.
fn matched(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    matches: Matches,
) -> gpui::Result<CapturedShot> {
    let candidate = fixture::low_tide_hours_matches(matches);
    Opened::beside_import(Folder::LowTideHours, candidate, "Low Tide Hours")
        .draw(renderer, name, board)
}

fn automatic(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    matched(renderer, name, board, Matches::Plain)
}

fn identify_musicbrainz_busy(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let candidate = fixture::low_tide_hours_busy();
    looked_up(renderer, name, board, FoundList::LowTideHoursBusy, candidate)
}

/// Low Tide Hours on Find online, as `candidate` reads it, in the Found list `list`.
fn looked_up(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    list: FoundList,
    candidate: FakeCandidate,
) -> gpui::Result<CapturedShot> {
    let row = "Low Tide Hours";
    let beside = Opened::beside_import(Folder::LowTideHours, candidate, row);
    Opened { list, ..beside }.draw(renderer, name, board)
}

fn searching(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    let candidate = fixture::low_tide_hours_searching();
    looked_up(renderer, name, board, FoundList::LowTideHoursSearching, candidate)
}

fn lookup_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let candidate = fixture::low_tide_hours_lookup_failed();
    looked_up(renderer, name, board, FoundList::LowTideHoursLookupFailed, candidate)
}

fn long_catalog(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    matched(renderer, name, board, Matches::LongCatalog)
}

fn records_differ(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    matched(renderer, name, board, Matches::RecordsDiffer)
}

fn search(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    searched(renderer, name, board, fixture::copper_sky())
}

fn search_musicbrainz_busy(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    searched(renderer, name, board, fixture::copper_sky_busy())
}

/// Copper Sky, as `candidate` reads it, after its title was searched for.
fn searched(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    candidate: FakeCandidate,
) -> gpui::Result<CapturedShot> {
    let row = "Copper Sky";
    let opened = Opened::beside_import(Folder::CopperSky, candidate, row);
    opened.capture(
        renderer,
        name,
        board,
        |_| (),
        |hands| {
            // The title bar's search field says Search too, and paints first. After it come
            // the section's header and, once the section is open, the button that searches.
            hands.press_nth("Search", 1)?;
            hands.press("Artist")?;
            hands.type_text("Odile Fen")?;
            hands.press("Album")?;
            hands.type_text("Copper Sky")?;
            hands.press_nth("Search", 2)
        },
    )
}

fn no_discogs_key(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let row = "Winter Kitchen";
    let opened = Opened::beside_import(Folder::WinterKitchen, fixture::winter_kitchen(), row);
    opened.capture(renderer, name, board, fixture::remove_discogs_key, |_| Ok(()))
}

/// Northbound identified and open, after `open` pressed its cover, which opens the lightbox.
fn lightbox_over(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
    open: impl FnOnce(&mut SceneHands<'_>) -> gpui::Result<()>,
) -> gpui::Result<CapturedShot> {
    let candidate = fixture::northbound(Northbound::Identified, false);
    Opened::northbound(candidate).capture(renderer, name, board, |_| (), open)
}

fn lightbox(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    lightbox_over(renderer, name, board, |hands| hands.press("cover.jpg"))
}

fn lightbox_loading(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    lightbox_over(renderer, name, board, |hands| {
        // The lightbox asks for the picture at the window's width.
        fixture::hold_lightbox_cover(hands.host, 1_400);
        hands.press("cover.jpg")
    })
}

fn lightbox_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    lightbox_over(renderer, name, board, |hands| {
        fixture::refuse_cover(hands.host, 1_400);
        hands.press("cover.jpg")
    })
}

fn list_empty(renderer: &ShotRenderer, name: &str, board: BoardSize) -> gpui::Result<CapturedShot> {
    section(renderer, name, board, main_window::library(), |_| Ok(()))
}

fn list_failed(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    // The library opens with the failure's alert, which the person closes first.
    window(renderer, name, board, fixture::unreadable_list(), |hands| {
        hands.press("OK")?;
        hands.press("Import")
    })
}

fn folder_not_watched(
    renderer: &ShotRenderer,
    name: &str,
    board: BoardSize,
) -> gpui::Result<CapturedShot> {
    let candidate = fixture::northbound(Northbound::Identified, false);
    Opened::northbound(candidate).capture(
        renderer,
        name,
        board,
        |_| (),
        |hands| {
            fixture::publish_unwatched_folder(hands.host);
            hands.settle()?;
            hands.press("Sorting, filtering and watched folders")?;
            hands.hover("Downloads")?;
            hands.pass(GpuiMenu::SUBMENU_WAIT)
        },
    )
}
