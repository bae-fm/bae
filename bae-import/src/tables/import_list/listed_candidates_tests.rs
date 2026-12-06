//! The releases the import list lists, as automation reads them: every kind,
//! in key order, with one statement.

use super::*;
use crate::tables::import_list::tests::*;
use bae_identify::IdentifyStateView;

const PATHS: [&str; 4] = ["Imported", "Invalid", "Pending", "Skipped"];

/// A pending candidate holding a draft, a skipped one, one this device
/// imported and a folder that failed validation, in a library of their own.
async fn listed_library() -> Library {
    let lib = Library::new().await;
    lib.run(lib.scan("Pending") + lib.scan("Skipped") + lib.skip("Skipped") + lib.scan("Imported"))
        .await;
    lib.run(lib.import_of(
        lib.candidate("Imported"),
        "Imported",
        "2026-01-01T00:00:00Z",
        "Album Title",
        Vec::new(),
    ))
    .await;
    lib.run(lib.scan_invalid("Invalid", None)).await;
    lib
}

/// The key a listed release is under, and whether it is a candidate.
fn listed_key(listed: &ListedCandidate) -> (crate::CandidateKey, bool) {
    match listed {
        ListedCandidate::Folder(folder) => (folder.candidate.key(), true),
        ListedCandidate::Invalid(row) => (row.candidate_key.clone(), false),
    }
}

#[tokio::test]
async fn the_list_reads_every_kind_of_release_in_key_order_with_one_statement() {
    let lib = listed_library().await;
    let counter = lib.db.track_work_for_test().await.unwrap();
    let listed = lib.tables().load_listed_candidates().await.unwrap();
    assert_eq!(counter.take().app_read_statements, 1);

    let mut expected: Vec<_> =
        PATHS.iter().map(|path| (lib.key(path), *path != "Invalid")).collect();
    expected.sort();
    assert_eq!(listed.iter().map(listed_key).collect::<Vec<_>>(), expected);
}

#[tokio::test]
async fn one_release_reads_with_one_statement() {
    let lib = listed_library().await;
    for path in PATHS {
        let counter = lib.db.track_work_for_test().await.unwrap();
        let listed = lib.tables().load_listed_candidate(&lib.key(path)).await.unwrap();
        assert_eq!(counter.take().app_read_statements, 1, "{path}");
        assert_eq!(listed.as_ref().map(listed_key), Some((lib.key(path), path != "Invalid")));
    }
}

/// A found verdict of two albums, whose release ids are `first` and `second`.
fn two_album_verdict(first: &str, second: &str) -> bae_identify::TerminalVerdict {
    let bae_identify::TerminalVerdict::Found { mut findings, track_count, ledger } =
        verdict(first, None)
    else {
        unreachable!("verdict builds a found verdict");
    };
    let mut other = findings.matches[0].clone();
    other.release_id = second.to_string();
    other.title = "Other Album".to_string();
    other.source_group_id = Some("group-2".to_string());
    findings.matches.push(other);
    findings.pressings = vec![0, 1];
    bae_identify::TerminalVerdict::Found { findings, track_count, ledger }
}

/// `verdict` with its first release's cover at `url`.
fn with_cover(
    mut verdict: bae_identify::TerminalVerdict,
    url: &str,
) -> bae_identify::TerminalVerdict {
    let bae_identify::TerminalVerdict::Found { findings, .. } = &mut verdict else {
        unreachable!("a found verdict");
    };
    findings.matches[0].cover_art = Some(bae_catalogs::remote_image::RemoteCover {
        image: bae_catalogs::remote_image::RemoteImageSet::original(url.to_string()),
        label: bae_catalogs::remote_image::CoverLabel::Lead { release_group: false },
        source: bae_catalogs::catalog::Catalog::MusicBrainz,
        standing: bae_catalogs::remote_image::CoverStanding::Stated,
    });
    verdict
}

/// The cover url of each card of a listed folder's stored verdict.
fn stored_covers(listed: &ListedCandidate) -> Vec<String> {
    let ListedCandidate::Folder(folder) = listed else {
        panic!("a folder was listed");
    };
    let IdentifyStateView::Found { cards, .. } = &folder.resumed_identify_state else {
        return Vec::new();
    };
    cards
        .groups
        .iter()
        .filter_map(|group| group.cover_art.as_ref().map(|cover| cover.image.url.clone()))
        .collect()
}

/// The ids of the cards of a listed folder's stored verdict, with the release
/// each card's rows lead with.
fn stored_cards(listed: &ListedCandidate) -> Vec<Vec<String>> {
    let ListedCandidate::Folder(folder) = listed else {
        panic!("a folder was listed");
    };
    let IdentifyStateView::Found { cards, .. } = &folder.resumed_identify_state else {
        return Vec::new();
    };
    cards
        .groups
        .iter()
        .map(|group| group.pressings().map(|row| row.lead().release_id.clone()).collect())
        .collect()
}

/// Each candidate's stored verdict comes back with the cards its own rows hold,
/// though the statement repeats a candidate's columns on each of its card rows.
#[tokio::test]
async fn each_candidate_reads_the_cards_of_its_own_verdict() {
    let lib = Library::new().await;
    lib.run(lib.scan("Two") + lib.scan("One") + lib.scan("None")).await;
    let (two, one, none) = (lib.candidate("Two"), lib.candidate("One"), lib.candidate("None"));
    store_verdict(
        &lib.db,
        &two,
        with_cover(two_album_verdict("two-a", "two-b"), "https://example.invalid/two.jpg"),
    )
    .await;
    store_verdict(
        &lib.db,
        &one,
        with_cover(verdict("one-a", None), "https://example.invalid/one.jpg"),
    )
    .await;

    let listed = lib.tables().load_listed_candidates().await.unwrap();

    let cards = |candidate: &FolderCandidate| {
        let found = listed.iter().find(|listed| listed_key(listed).0 == candidate.key());
        stored_cards(found.expect("the candidate is listed"))
    };
    assert_eq!(listed.len(), 3);
    assert_eq!(cards(&one), [["one-a"]]);
    assert_eq!(cards(&none), Vec::<Vec<String>>::new());
    let mut leads: Vec<String> = cards(&two).into_iter().flatten().collect();
    leads.sort();
    assert_eq!(leads, ["two-a", "two-b"]);
    assert_eq!(cards(&two).len(), 2, "its two albums are two cards");
    let covers = |candidate: &FolderCandidate| {
        let found = listed.iter().find(|listed| listed_key(listed).0 == candidate.key());
        stored_covers(found.expect("the candidate is listed"))
    };
    assert_eq!(covers(&one), ["https://example.invalid/one.jpg"]);
    assert_eq!(covers(&two), ["https://example.invalid/two.jpg"]);
}
