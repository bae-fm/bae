//! The reads that may do what the others may not, and why. The test fails for
//! a read in this list that no longer needs to be.

use crate::{
    ALBUMS, ALBUMS_AFTER_THE_PLAYING, ALBUMS_OF_ONE_PERSON, FILTERED_ALBUMS,
    FILTERED_ALBUMS_OF_ONE_PERSON, TRACKS,
};
use coven::growth::{Allowance, Allows};

/// Reads whose steps grow as much as the stores of some series do, so on a
/// library of the most albums they may take more than the most steps.
struct Grows {
    with: &'static [&'static str],
    why: &'static str,
    reads: &'static [&'static str],
}

/// Reads that find no row in the test's libraries. Their steps count the work
/// of finding none.
struct NoRow {
    why: &'static str,
    reads: &'static [&'static str],
}

/// Each allowance of the test.
pub(crate) fn allowances() -> Vec<Allowance> {
    let grow = GROW.iter().flat_map(|group| {
        group.reads.iter().flat_map(|read| {
            group.with.iter().map(|of| Allowance {
                read,
                allows: Allows::GrowthWith(of),
                reason: group.why,
            })
        })
    });
    let find_none = FIND_NONE.iter().flat_map(|group| {
        group.reads.iter().map(|read| Allowance { read, allows: Allows::NoRows, reason: group.why })
    });
    let more = MORE_STEPS.iter().map(|&(read, reason)| Allowance {
        read,
        allows: Allows::MoreSteps,
        reason,
    });
    grow.chain(find_none).chain(more).collect()
}

/// Reads of the whole library, which no screen runs.
const MORE_STEPS: &[(&str, &str)] = &[
    (
        "bae_import_tables::folder_scans::file_reads::KnownOfRootRows",
        "A scan of a watched folder reads once what bae knows of each file in it, so that it \
         opens only the files that changed.",
    ),
    (
        "bae_mcp::reads::candidates::ListedCandidates",
        "The automation tools list each folder to import with what bae found for it, and they \
         ask for the whole list at once.",
    ),
];

const COUNTS: &str =
    "A list shows how many rows it has, how many come before a place in it or how long they \
     play, and SQLite passes them one by one in an index.";
const PERSON_COUNTS: &str =
    "The read says how many albums each section of a person's page has, or how many releases \
     each artist has, and counts them one by one.";
const KEYS: &str =
    "A jump to a place in a list reads the key of the row there, and SQLite passes each index \
     entry before it.";
const NUMBERED: &str =
    "The import list opens at a place, selects rows or moves between them, and it numbers its \
     folders in the order it shows them to do so.";
const FILTERED_FOLDERS: &str =
    "No index has the folders that a filter or a search of the import list keeps, so SQLite \
     passes the others in the list's order.";
const SELECTED: &str =
    "The person selected the tracks from one row of a list to another, or picked some, and the \
     read looks for them among the rows.";
const SEARCHED: &str =
    "A search reads each match of its text to find the ones it shows first, and the test \
     searches for a text that each row matches.";
const RANDOM: &str =
    "A Subsonic client can ask for albums in a random order, which no index has, so SQLite gives \
     each album a random number and sorts them.";
const SEARCHED_STORAGE: &str =
    "The Storage Manager's search finds the albums through each entry that matches its text, \
     and the test searches for a text that each one matches.";
const ROLES: &str =
    "No index has a person's albums under one role in the page's order, so SQLite reads each \
     of the person's credits and sorts the albums.";
const TIES: &str =
    "These albums have the same artist, and SQLite sorts the rows that an index leaves tied.";
const SECTIONS: &str =
    "The read returns the sections of the grid by artist in one row, with a value for each \
     album.";
const ONE_RELEASE: &str =
    "The read returns a release or a folder in one row, with each of its tracks or files in \
     it.";
const PARTS_OF_ONE: &str =
    "The read checks each track or file of a release or folder to find those it returns.";
const TRACK_NUMBERS: &str =
    "The read states the number of a track, and numbers the tracks of its release to know it.";
const QUEUED: &str =
    "The sync status says how much waits to be sent, and coven counts it, one row for each \
     change.";
const DOWNLOADS: &str =
    "The line says how far the downloads are, and the read counts their releases.";
const IDENTIFYING: &str =
    "The read compares the places of the folders that bae is identifying, to find the first \
     one in the import list.";
const SCANS: &str =
    "A scan reads this once, and checks each folder or file it stored against what is on the \
     disk now.";

const GROW: &[Grows] = &[
    Grows { with: &[ALBUMS], why: RANDOM, reads: &["bae_subsonic::reads::AlbumsAtRandom"] },
    Grows { with: &[ALBUMS], why: SEARCHED, reads: &["bae_subsonic::reads::Search"] },
    Grows {
        with: &[ALBUMS],
        why: COUNTS,
        reads: &[
            "bae_bridge_albums::reads::album_grid::list::GroupedAlbumCounts",
            "bae_bridge_albums::reads::artist_list::list::ArtistBeforeByAlbums",
            "bae_bridge_albums::reads::artist_list::list::ArtistBeforeByAlbumsNameBack",
            "bae_bridge_albums::reads::artist_list::list::ArtistBeforeByName",
            "bae_bridge_albums::reads::composer_list::place_reads::ComposerBeforeByCount",
            "bae_bridge_albums::reads::composer_list::place_reads::ComposerBeforeByCountNameBack",
            "bae_bridge_albums::reads::composer_list::place_reads::ComposerBeforeByName",
            "bae_bridge_playlists::reads::playlists::PlaylistAddTargets",
            "bae_bridge_playlists::reads::playlists::PlaylistPageHead",
            "bae_bridge_playlists::reads::playlists::SidebarPlaylists",
            "bae_import_list::summary::SearchCount",
            "bae_views::history::HistoryTotals",
            "bae_views::history::MemberPlaysBefore",
            "bae_views::history::PlaysBefore",
        ],
    },
    Grows {
        with: &[ALBUMS, ALBUMS_OF_ONE_PERSON],
        why: COUNTS,
        reads: &[
            "bae_bridge_albums::reads::album_grid::numbered_reads::FlatAlbumPlaceRead",
            "bae_bridge_albums::reads::album_grid::numbered_reads::GroupedAlbumPlaceRead",
            "bae_bridge_albums::reads::album_grid::position_reads::FlatBefore",
            "bae_bridge_albums::reads::album_grid::position_reads::GroupedBefore",
            "bae_bridge_transfers::reads::storage_list::position_reads::AllBeforeAdded",
            "bae_bridge_transfers::reads::storage_list::position_reads::AllBeforeAddedBack",
            "bae_bridge_transfers::reads::storage_list::position_reads::AllBeforeArtist",
            "bae_bridge_transfers::reads::storage_list::position_reads::AllBeforeArtistBack",
            "bae_bridge_transfers::reads::storage_list::position_reads::AllBeforeFiles",
            "bae_bridge_transfers::reads::storage_list::position_reads::AllBeforeFilesBack",
            "bae_bridge_transfers::reads::storage_list::position_reads::AllBeforeMedia",
            "bae_bridge_transfers::reads::storage_list::position_reads::AllBeforeMediaBack",
            "bae_bridge_transfers::reads::storage_list::position_reads::AllBeforeSize",
            "bae_bridge_transfers::reads::storage_list::position_reads::AllBeforeSizeBack",
            "bae_bridge_transfers::reads::storage_list::position_reads::AllBeforeStorage",
            "bae_bridge_transfers::reads::storage_list::position_reads::AllBeforeStorageBack",
            "bae_bridge_transfers::reads::storage_list::position_reads::AllBeforeTitle",
            "bae_bridge_transfers::reads::storage_list::position_reads::AllBeforeTitleBack",
            "bae_bridge_transfers::reads::storage_list::position_reads::KeptBeforeAdded",
            "bae_bridge_transfers::reads::storage_list::position_reads::KeptBeforeAddedBack",
            "bae_bridge_transfers::reads::storage_list::position_reads::KeptBeforeArtist",
            "bae_bridge_transfers::reads::storage_list::position_reads::KeptBeforeArtistBack",
            "bae_bridge_transfers::reads::storage_list::position_reads::KeptBeforeFiles",
            "bae_bridge_transfers::reads::storage_list::position_reads::KeptBeforeFilesBack",
            "bae_bridge_transfers::reads::storage_list::position_reads::KeptBeforeMedia",
            "bae_bridge_transfers::reads::storage_list::position_reads::KeptBeforeMediaBack",
            "bae_bridge_transfers::reads::storage_list::position_reads::KeptBeforeSize",
            "bae_bridge_transfers::reads::storage_list::position_reads::KeptBeforeSizeBack",
            "bae_bridge_transfers::reads::storage_list::position_reads::KeptBeforeStorage",
            "bae_bridge_transfers::reads::storage_list::position_reads::KeptBeforeStorageBack",
            "bae_bridge_transfers::reads::storage_list::position_reads::KeptBeforeTitle",
            "bae_bridge_transfers::reads::storage_list::position_reads::KeptBeforeTitleBack",
        ],
    },
    Grows {
        with: &[ALBUMS, FILTERED_ALBUMS, ALBUMS_OF_ONE_PERSON, FILTERED_ALBUMS_OF_ONE_PERSON],
        why: COUNTS,
        reads: &[
            "bae_bridge_transfers::reads::phone_releases::PhoneReleaseTotals",
            "bae_bridge_transfers::reads::phone_releases::PhoneReleasesBefore",
        ],
    },
    Grows {
        with: &[ALBUMS_AFTER_THE_PLAYING],
        why: COUNTS,
        reads: &[
            "bae_bridge_playback::reads::upcoming::CountOrdered",
            "bae_bridge_playback::reads::upcoming::CountShuffled",
        ],
    },
    Grows {
        with: &[ALBUMS_OF_ONE_PERSON],
        why: COUNTS,
        reads: &[
            "bae_bridge_people::reads::composer_page::ComposerPageLength",
            "bae_bridge_people::reads::composer_page::ComposerPageRowsBefore",
            "bae_bridge_people::reads::person_albums::PersonAlbumCount",
        ],
    },
    Grows {
        with: &[ALBUMS_OF_ONE_PERSON],
        why: PERSON_COUNTS,
        reads: &[
            "bae_bridge_people::reads::person_page::MergeSectionsOf",
            "bae_bridge_people::reads::person_page::PersonSectionsOf",
            "bae_subsonic::reads::EveryArtist",
        ],
    },
    Grows {
        with: &[ALBUMS],
        why: KEYS,
        reads: &[
            "bae_bridge_albums::reads::artist_list::list::ArtistKeyAtByName",
            "bae_views::history::MemberPlayAt",
        ],
    },
    Grows {
        with: &[ALBUMS, ALBUMS_OF_ONE_PERSON],
        why: KEYS,
        reads: &[
            "bae_bridge_albums::reads::album_grid::key_reads::FlatKeyAt",
            "bae_bridge_transfers::reads::storage_list::key_reads::KeptKeyAtAdded",
            "bae_bridge_transfers::reads::storage_list::key_reads::KeptKeyAtAddedBack",
            "bae_bridge_transfers::reads::storage_list::key_reads::KeptKeyAtArtist",
            "bae_bridge_transfers::reads::storage_list::key_reads::KeptKeyAtArtistBack",
            "bae_bridge_transfers::reads::storage_list::key_reads::KeptKeyAtFiles",
            "bae_bridge_transfers::reads::storage_list::key_reads::KeptKeyAtFilesBack",
            "bae_bridge_transfers::reads::storage_list::key_reads::KeptKeyAtMedia",
            "bae_bridge_transfers::reads::storage_list::key_reads::KeptKeyAtMediaBack",
            "bae_bridge_transfers::reads::storage_list::key_reads::KeptKeyAtSize",
            "bae_bridge_transfers::reads::storage_list::key_reads::KeptKeyAtSizeBack",
            "bae_bridge_transfers::reads::storage_list::key_reads::KeptKeyAtStorage",
            "bae_bridge_transfers::reads::storage_list::key_reads::KeptKeyAtStorageBack",
            "bae_bridge_transfers::reads::storage_list::key_reads::KeptKeyAtTitle",
            "bae_bridge_transfers::reads::storage_list::key_reads::KeptKeyAtTitleBack",
        ],
    },
    Grows {
        with: &[ALBUMS, FILTERED_ALBUMS],
        why: KEYS,
        reads: &[
            "bae_bridge_import::reads::key_at::NewestFirstKeyAt",
            "bae_bridge_import::reads::key_at::OldestFirstKeyAt",
            "bae_bridge_import::reads::key_at::PathAscendingKeyAt",
            "bae_bridge_import::reads::key_at::PathDescendingKeyAt",
        ],
    },
    Grows {
        with: &[ALBUMS, FILTERED_ALBUMS, ALBUMS_OF_ONE_PERSON, FILTERED_ALBUMS_OF_ONE_PERSON],
        why: KEYS,
        reads: &["bae_bridge_transfers::reads::phone_releases::PhoneReleaseKeyAt"],
    },
    Grows {
        with: &[ALBUMS_OF_ONE_PERSON],
        why: KEYS,
        reads: &[
            "bae_bridge_albums::reads::album_grid::key_reads::GroupedKeyAt",
            "bae_bridge_people::reads::composer_page::ComposerPageKeyAt",
            "bae_bridge_people::reads::person_albums::PersonAlbumKeyAt",
        ],
    },
    Grows {
        with: &[ALBUMS, FILTERED_ALBUMS],
        why: NUMBERED,
        reads: &[
            "bae_bridge_import::reads::release_beside::ShownRangeBeside",
            "bae_bridge_import::reads::reveal::Revealed",
            "bae_bridge_import::reads::selected_rows::Selected",
            "bae_bridge_import::reads::shown_releases::KeysBetween",
            "bae_bridge_import::reads::shown_releases::ShownKeys",
            "bae_bridge_import::reads::shown_releases::ShownPosition",
            "bae_bridge_import::reads::shown_releases::ShownTyped",
            "bae_bridge_import::reads::view_change::Opening",
            "bae_import_list::list_items::PathDescendingPosition",
        ],
    },
    Grows {
        with: &[FILTERED_ALBUMS],
        why: FILTERED_FOLDERS,
        reads: &[
            "bae_import_list::top_reads::NewestFirstTop",
            "bae_import_list::top_reads::OldestFirstTop",
            "bae_import_list::top_reads::PathAscendingTop",
            "bae_import_list::top_reads::PathDescendingTop",
            "bae_import_list::window_reads::NewestFirstWindow",
            "bae_import_list::window_reads::OldestFirstWindow",
            "bae_import_list::window_reads::PathAscendingWindow",
            "bae_import_list::window_reads::PathDescendingWindow",
        ],
    },
    Grows {
        with: &[ALBUMS],
        why: SELECTED,
        reads: &[
            "bae_bridge_shared::reads::playlist_order::PlaylistPickedTracks",
            "bae_views::history::HistoryPickedTracks",
            "bae_views::history::MemberHistoryPickedTracks",
        ],
    },
    Grows {
        with: &[ALBUMS, ALBUMS_AFTER_THE_PLAYING],
        why: SELECTED,
        reads: &[
            "bae_playback::tables::queue_reads::UpcomingPickedTracks",
            "bae_playback::tables::queue_reads::UpcomingTrackRange",
        ],
    },
    Grows {
        with: &[ALBUMS, ALBUMS_OF_ONE_PERSON, TRACKS],
        why: SELECTED,
        reads: &["bae_views::library_search::FoundPickedTracks"],
    },
    Grows {
        with: &[ALBUMS_OF_ONE_PERSON],
        why: SELECTED,
        reads: &["bae_views::composer_detail::ComposerCreditPickedTracks"],
    },
    Grows {
        with: &[ALBUMS_OF_ONE_PERSON, TRACKS],
        why: SELECTED,
        reads: &["bae_views::library_search::FoundTrackRange"],
    },
    Grows {
        with: &[ALBUMS, ALBUMS_OF_ONE_PERSON],
        why: SEARCHED,
        reads: &[
            "bae_bridge_people::reads::artist_search::ArtistSearchTop",
            "bae_bridge_people::reads::artist_search::ArtistSearchWindow",
            "bae_bridge_search::reads::albums::SearchAlbums",
            "bae_bridge_search::reads::results::LibrarySearch",
            "bae_mcp::reads::search::FoundInLibrary",
        ],
    },
    Grows {
        with: &[ALBUMS, ALBUMS_OF_ONE_PERSON, TRACKS],
        why: SEARCHED,
        reads: &[
            "bae_bridge_search::reads::albums::SearchAlbumCount",
            "bae_bridge_search::reads::results::TopPlayable",
        ],
    },
    Grows {
        with: &[ALBUMS, TRACKS],
        why: SEARCHED,
        reads: &[
            "bae_bridge_people::reads::artist_search::ArtistSearchBefore",
            "bae_bridge_people::reads::artist_search::ArtistSearchCount",
            "bae_bridge_people::reads::artist_search::ArtistSearchKeyAt",
        ],
    },
    Grows {
        with: &[ALBUMS, ALBUMS_OF_ONE_PERSON],
        why: SEARCHED_STORAGE,
        reads: &["bae_bridge_transfers::reads::storage_list::reads::StorageBetween"],
    },
    Grows {
        with: &[ALBUMS, ALBUMS_OF_ONE_PERSON, TRACKS],
        why: SEARCHED_STORAGE,
        reads: &[
            "bae_bridge_transfers::reads::storage_list::reads::StorageReleasePosition",
            "bae_bridge_transfers::reads::storage_selection::StorageSelectionOf",
        ],
    },
    Grows {
        with: &[ALBUMS, FILTERED_ALBUMS, ALBUMS_OF_ONE_PERSON, FILTERED_ALBUMS_OF_ONE_PERSON],
        why: SEARCHED_STORAGE,
        reads: &[
            "bae_bridge_transfers::reads::storage_list::arrow_keys::StorageBeside",
            "bae_bridge_transfers::reads::storage_list::found_reads::FoundKeyAt",
            "bae_bridge_transfers::reads::storage_list::found_reads::FoundTop",
            "bae_bridge_transfers::reads::storage_list::found_reads::FoundWindow",
        ],
    },
    Grows {
        with: &[
            ALBUMS,
            FILTERED_ALBUMS,
            ALBUMS_OF_ONE_PERSON,
            FILTERED_ALBUMS_OF_ONE_PERSON,
            TRACKS,
        ],
        why: SEARCHED_STORAGE,
        reads: &[
            "bae_bridge_transfers::reads::storage_list::found_reads::FoundBefore",
            "bae_bridge_transfers::reads::storage_list::found_reads::FoundTotals",
        ],
    },
    Grows {
        with: &[FILTERED_ALBUMS, FILTERED_ALBUMS_OF_ONE_PERSON, TRACKS],
        why: SEARCHED_STORAGE,
        reads: &["bae_bridge_transfers::reads::storage_list::reads::StorageIds"],
    },
    Grows {
        with: &[FILTERED_ALBUMS, FILTERED_ALBUMS_OF_ONE_PERSON],
        why: ROLES,
        reads: &["bae_bridge_people::reads::person_albums::PersonAlbumKeyAt"],
    },
    Grows {
        with: &[FILTERED_ALBUMS_OF_ONE_PERSON],
        why: ROLES,
        reads: &[
            "bae_bridge_people::reads::person_albums::PersonAlbumCount",
            "bae_bridge_people::reads::person_albums::PersonAlbumTop",
            "bae_bridge_people::reads::person_albums::PersonAlbumWindow",
        ],
    },
    Grows {
        with: &[ALBUMS_OF_ONE_PERSON],
        why: TIES,
        reads: &[
            "bae_bridge_albums::reads::album_grid::page_reads::FlatPage",
            "bae_bridge_albums::reads::album_grid::top_reads::FlatTop",
            "bae_bridge_albums::reads::album_grid::top_reads::GroupedTop",
            "bae_bridge_albums::reads::album_grid::window_reads::FlatWindow",
            "bae_bridge_albums::reads::album_grid::window_reads::GroupedWindow",
        ],
    },
    Grows {
        with: &[ALBUMS_OF_ONE_PERSON],
        why: SECTIONS,
        reads: &[
            "bae_bridge_albums::reads::album_grid::list::AscendingArtistSections",
            "bae_bridge_albums::reads::album_grid::list::DescendingArtistSections",
        ],
    },
    Grows {
        with: &[TRACKS],
        why: ONE_RELEASE,
        reads: &[
            "bae_bridge_albums::reads::album_track_list::AlbumTrackListOf",
            "bae_bridge_albums::reads::release_details::ReleaseDetailsOf",
            "bae_bridge_import::reads::pane::ShownPaneHead",
            "bae_bridge_transfers::reads::storage_inspector::InspectedRelease",
            "bae_import_list::pane_read::PaneSummary",
            "bae_import_tables::folder_scans::read::ItemsAtKeys",
            "bae_import_tables::folder_scans::tag_snapshot::EntryTagSnapshotAt",
            "bae_import_tables::import_state::blank_draft_rows::BlankDraftOf",
            "bae_import_tables::import_state::preparation_rows::PreparationOf",
            "bae_import_tables::import_state::verdict_rows::CandidateAnswer",
            "bae_import_tables::release_edit::reads::EditorHead",
            "bae_import_tables::release_edit::save_inputs::SaveInputs",
            "bae_import_tables::release_groupings::entry::CandidateEntryAt",
            "bae_mcp::reads::candidates::ListedCandidateOf",
            "bae_mcp::reads::candidates::ListedCandidates",
            "bae_mcp::reads::release::ReleaseOf",
            "bae_records::records::layout::LaidReleaseLayout",
            "bae_records::records::release_edit_rows::OneEditorRelease",
            "bae_records::records::release_with_files::OneReleaseWithFiles",
        ],
    },
    Grows {
        with: &[TRACKS],
        why: PARTS_OF_ONE,
        reads: &[
            "bae_bridge_import::reads::pane::ShownPaneLeftOut",
            "bae_import_list::pane_read::PaneImages",
            "bae_import_list::pane_read::PaneUnplayedFiles",
            "bae_import_tables::import_state::preparation_rows::DraftTrackWithoutUnit",
            "bae_import_tables::import_state::preparation_rows::LeftOutAudioOf",
            "bae_records::records::editor_files::EditorFileRows",
        ],
    },
    Grows {
        with: &[TRACKS],
        why: TRACK_NUMBERS,
        reads: &[
            "bae_records::records::track_audio::OneTrackTags",
            "bae_records::records::track_audio::TrackAndNextForSave",
            "bae_subsonic::reads::OneSong",
        ],
    },
    Grows {
        with: &[ALBUMS],
        why: QUEUED,
        reads: &[
            "bae_bridge_settings::reads::invites::InviteOfId",
            "bae_bridge_sync::reads::sync_activity::SyncIndicatorShown",
            "bae_bridge_sync::reads::sync_activity::SyncingShown",
            "bae_bridge_sync::reads::sync_status::SyncStatusShown",
            "bae_sync_status::sync_status::status_query::LibrarySyncStatus",
        ],
    },
    Grows {
        with: &[ALBUMS],
        why: DOWNLOADS,
        reads: &["bae_bridge_sync::reads::sync_activity::DownloadLineShown"],
    },
    Grows {
        with: &[ALBUMS],
        why: IDENTIFYING,
        reads: &["bae_bridge_import::reads::first_identifying::FirstIdentifying"],
    },
    Grows {
        with: &[ALBUMS],
        why: SCANS,
        reads: &[
            "bae_import_tables::folder_scans::reading::FolderOtherGenerationEntries",
            "bae_import_tables::folder_scans::write::OtherGenerationEntries",
        ],
    },
    Grows {
        with: &[TRACKS],
        why: SCANS,
        reads: &["bae_import_tables::folder_scans::file_reads::KnownOfRootRows"],
    },
];

const FIND_NONE: &[NoRow] = &[
    NoRow {
        why: "Nothing plays in the test, and it has no other player.",
        reads: &[
            "bae_bridge_playback::reads::MediaControl",
            "bae_bridge_playback::reads::PlaybackValues",
            "bae_bridge_playback::reads::Preview",
            "bae_bridge_playback::reads::cast::ListedCastReceivers",
            "bae_bridge_playback::reads::timeline::Timeline",
        ],
    },
    NoRow {
        why: "The library is on one device and has no cloud storage, so it has no invite, \
             upload, setup or other device.",
        reads: &[
            "bae_bridge_settings::reads::invites::FirstWaitingRequest",
            "bae_bridge_settings::reads::invites::InviteOfId",
            "bae_bridge_settings::reads::invites::ListedInvites",
            "bae_bridge_sync::reads::sync_activity::UploadingLineShown",
            "bae_records::records::release_locality::ReleaseMoves",
            "bae_store::release_files::OtherDeviceRegistration",
            "bae_sync_status::sync_status::storage_setup::EndedSetups",
            "bae_sync_status::sync_status::storage_setup::SetupOutcome",
            "bae_transfers::storage_actions::ReleasesOffering",
        ],
    },
    NoRow {
        why: "The person saved no export preset.",
        reads: &["bae_bridge_settings::reads::saving::SavePresetShown"],
    },
    NoRow {
        why: "The person typed no search for a folder to import.",
        reads: &[
            "bae_bridge_import::reads::typed_search::ShownSearchCards",
            "bae_bridge_import::reads::typed_search::ShownSearchSources",
            "bae_import_tables::import_state::match_record::SearchRunMatches",
            "bae_import_tables::import_state::search_rows::KeySearch",
            "bae_import_tables::import_state::search_rows::SearchFirstListing",
            "bae_import_tables::import_state::search_rows::SearchesHoldingSource",
        ],
    },
    NoRow {
        why: "The test keeps a cover and a picture of a person, and no other picture.",
        reads: &[
            "bae_bridge_import::reads::invalid_folder::InvalidImages",
            "bae_bridge_people::reads::person_pictures::PersonPictureOf",
            "bae_import_list::pane_read::PaneImages",
            "bae_import_tables::folder_scans::tag_snapshot::StoredEmbeddedPicture",
            "bae_import_tables::picture_copies::EmbeddedPictureOwner",
            "bae_import_tables::picture_copies::FolderPictureOwner",
            "bae_local_cache::entries::TilePyramid",
            "bae_records::records::editor_files::EditorImageRows",
            "bae_records::records::files::EmbeddedPictureFiles",
            "bae_records::records::files::EmbeddedPictureOfHash",
            "bae_records::records::files::OneKeptPersonPicture",
            "bae_records::records::files::PreviewOfFile",
        ],
    },
    NoRow {
        why: "The named folder and release have audio files alone, with no CUE sheet, and a \
             track plays from each one.",
        reads: &[
            "bae_bridge_import::reads::pane::ShownPaneLeftOut",
            "bae_bridge_import::reads::pane::ShownSheetLineChoices",
            "bae_import_list::pane_read::PaneUnplayedFiles",
            "bae_import_tables::import_state::preparation_rows::DraftTrackWithoutUnit",
            "bae_import_tables::import_state::preparation_rows::LeftOutAudioOf",
            "bae_import_tables::release_edit::reads::EditorFilesToRead",
            "bae_records::records::editor_files::EditorFileRows",
            "bae_records::records::release_tracks::GivenSidePlaces",
        ],
    },
    NoRow {
        why: "The scans in the test find each folder again, state no tags and record no folder \
             dates or sidecars.",
        reads: &[
            "bae_import_tables::folder_scans::ScanDirectories",
            "bae_import_tables::folder_scans::file_decisions::ReleasesReadingFiles",
            "bae_import_tables::folder_scans::file_reads::ScanBatchReadings",
            "bae_import_tables::folder_scans::reading::FolderOtherGenerationEntries",
            "bae_import_tables::folder_scans::sidecar::OtherGenerationSidecars",
            "bae_import_tables::folder_scans::sidecar::OtherGenerationSidecarsUnder",
            "bae_import_tables::folder_scans::sidecar::SidecarAt",
            "bae_import_tables::folder_scans::sidecar::SidecarsHolding",
            "bae_import_tables::folder_scans::tag_snapshot::TagSnapshotAt",
            "bae_import_tables::folder_scans::write::OtherGenerationEntries",
        ],
    },
    NoRow {
        why: "bae shows which folder it is scanning from what runs, and the test runs no \
             scanner.",
        reads: &["bae_bridge_import::reads::folder_scans::ScanningFolders"],
    },
    NoRow {
        why: "The person combined two folders themselves, and no scan and no other release made \
             that grouping wrong.",
        reads: &[
            "bae_import_tables::release_groupings::BlockedInFolder",
            "bae_import_tables::release_groupings::ParentFilesReader",
            "bae_import_tables::release_groupings::folder_readings::AnchoredGrouping",
        ],
    },
    NoRow {
        why: "bae imported none of the folders in the test, so no release has an origin among \
             them.",
        reads: &["bae_import_tables::import_origin::OriginOf"],
    },
    NoRow {
        why: "The draft of the named folder credits no one, and no catalog names the person of \
             a credit.",
        reads: &[
            "bae_bridge_import::reads::pane::ShownPaneAlbumArtists",
            "bae_import_tables::credit_resolutions::ChangedCreditAnswer",
            "bae_import_tables::credit_resolutions::DueCredit",
            "bae_import_tables::release_edit::reads::EditorAlbumArtists",
            "bae_records::records::credit_candidates::CreditCandidatesOfCredits",
        ],
    },
    NoRow {
        why: "The test stores no release or album that a catalog sent, and applies none to a \
             draft.",
        reads: &[
            "bae_import_tables::album_link_rows::GroupAlbumLinks",
            "bae_import_tables::catalog_apply_steps::StepOfApply",
            "bae_import_tables::import_state::claim_rows::LinksClaimingAlbums",
            "bae_import_tables::import_state::claim_rows::LinksClaimingReleases",
            "bae_import_tables::source_releases::StoredUnfetched",
            "bae_import_tables::source_releases::reads::ReleasesWithKeptAlbums",
            "bae_records::records::release_records::AlbumRecordsNameOfJson",
        ],
    },
    NoRow {
        why: "The identification of the named folder found one release, with no signals from a \
             run, and the person changed nothing in it.",
        reads: &[
            "bae_import_tables::import_state::lookup_choice_rows::LookupChoicesOf",
            "bae_import_tables::import_state::pane_failure_rows::StoredPaneFailure",
            "bae_import_tables::import_state::run_rows::RunSignals",
            "bae_import_tables::import_state::shared_album_rows::SharedAlbumOf",
            "bae_import_tables::import_state::verdict_layout::DiscountedCatalogs",
            "bae_import_tables::import_state::verdict_layout::RunSignalsId",
        ],
    },
    NoRow {
        why: "The read looks for a label, a person or a text by an id or a name, and the \
             library has none under it.",
        reads: &[
            "bae_records::records::label_resolution::LabelsHoldingId",
            "bae_records::records::label_resolution::LabelsNamedBy",
            "bae_records::records::label_resolution::UnmergedLabelsKeyed",
            "bae_records::records::person_catalog_link::DiscogsHolders",
            "bae_records::records::person_catalog_link::MusicBrainzHolders",
            "bae_records::records::person_edit::TextInLanguage",
            "bae_records::records::person_names::HoldersOfOtherName",
        ],
    },
    NoRow {
        why: "Each release in the test has a track.",
        reads: &["bae_playback::tables::queue_fill::TracklessReleases"],
    },
    NoRow {
        why: "No fold in the test hides a release.",
        reads: &["bae_bridge_import::reads::view_change::HiddenByFolds"],
    },
];
