//! Which writes rerun the album grid's windows, each its own live query, and
//! its count.

use super::*;

/// Three windows of the grid, each its own live query: the first row, the
/// second and third, and the fourth on. The first two hold as many rows as
/// their limits, and the last reaches the grid's end.
async fn three_windows(
    db: &Store,
    sort: &[BridgeSortCriterion],
    group_by_artist: bool,
) -> [ListWindow; 3] {
    let second = key_of_row(db, sort, group_by_artist, 1).await;
    let fourth = key_of_row(db, sort, group_by_artist, 3).await;
    [top(1), from_key(second, 2), from_key(fourth, 50)]
}

/// Windows of the grid, flat or grouped by artist, each its own live query,
/// and the grid's count its own. A write that adds a row reruns the count, the
/// window that takes the row and each window that starts after it, whose start
/// it moves. A window reruns for no other row, unless the row ties on the
/// grid's first sort column with the window's start or its last row.
#[tokio::test]
async fn a_write_reruns_the_count_and_the_windows_at_and_after_its_row() {
    a_write_reruns_what_its_row_moves(|_| Vec::new()).await;
}

/// The same with Album B's card asked about, which marks its row.
#[tokio::test]
async fn a_write_reruns_the_same_with_a_card_set() {
    a_write_reruns_what_its_row_moves(|group_by_artist| {
        vec![BridgeAlbumCard {
            album_id: grouped_album(1),
            section_id: group_by_artist.then(|| PERSON_B.to_string()),
        }]
    })
    .await;
}

/// Run the writes against windows asked about `cards_of` the grid, flat or
/// grouped.
async fn a_write_reruns_what_its_row_moves(cards_of: fn(bool) -> Vec<BridgeAlbumCard>) {
    for group_by_artist in [false, true] {
        let (db, _dir) = grouped_library().await;
        let sort = [BridgeSortCriterion {
            field: BridgeSortField::Title,
            direction: BridgeSortDirection::Ascending,
        }];
        // Flat: A, then B and C, then D and E. Grouped: E, then B and D,
        // then A and C.
        let windows = three_windows(&db, &sort, group_by_artist).await;
        let (first_person, gap) = if group_by_artist {
            (PERSON_C, ("Album F", PERSON_C))
        } else {
            (PERSON_A, ("Album AA", PERSON_A))
        };
        // Each album, by title and artist, with the windows it reruns.
        let writes = [
            // B's, between Album B and Album D grouped or flat: in the
            // second window, and before the third's start.
            ("Album BB", PERSON_B, [false, true, true]),
            // First in the grid: in the first window, and before the others.
            ("Album 0", first_person, [true, true, true]),
            // After the first window's last row, Album 0, and before the
            // second window's first row, Album B: in no window, and before
            // the second and third. Grouped, the artists come first, and it
            // ties with Album 0 on its artist, so it reruns the first window.
            (gap.0, gap.1, [group_by_artist, true, true]),
            // Last in the grid: in the last window, which reaches the end.
            ("Album Z", PERSON_A, [false, false, true]),
        ];
        for (at, (title, artist, reruns)) in writes.into_iter().enumerate() {
            // Each write meets windows that have read the grid as it is.
            let mut live: Vec<_> = windows
                .iter()
                .map(|window| {
                    let cards = cards_of(group_by_artist);
                    subscribe_album_window(&db, &sort, group_by_artist, window.clone(), cards)
                })
                .collect();
            let mut count = subscribe_album_count(&db, group_by_artist);
            for query in &mut live {
                tokio::time::timeout(HANG_GUARD, query.next_inline())
                    .await
                    .unwrap()
                    .unwrap()
                    .result
                    .unwrap();
            }
            count.next_inline().await.expect("the query stays open").unwrap();
            let id = grouped_album(5 + at as u32);
            RecordsFixture::new()
                .album(&id, title, None, &[artist])
                .release(&id, &grouped_release(5 + at as u32))
                .write(&test_records(&db))
                .await;
            let marked: Vec<bool> = live.iter().map(|query| query.is_marked_for_rerun()).collect();
            assert_eq!(marked, reruns, "{title} grouped {group_by_artist}");
            assert!(count.is_marked_for_rerun(), "{title}");
        }
        let second = window_under(&db, &sort, group_by_artist, windows[1].clone()).await;
        assert!(second.rows.iter().any(|(row, _key)| row.album.title == "Album BB"));
    }
}

/// Whatever the grid's order, flat or grouped by artist, a write adding an
/// album reruns the window that then holds it and each window whose start it
/// moves, and otherwise only a window whose start or full window's last row
/// ties with it on the grid's first sort column: no full window whose last row
/// comes before it there.
async fn a_write_reruns_only_the_windows_it_joins_or_moves_under(
    sort: &[BridgeSortCriterion],
    group_by_artist: bool,
) {
    let mut wrong = Vec::new();
    let (db, _dir) = grouped_library().await;
    let windows = three_windows(&db, sort, group_by_artist).await;
    let mut live: Vec<_> = windows
        .iter()
        .map(|window| {
            subscribe_album_window(&db, sort, group_by_artist, window.clone(), Vec::new())
        })
        .collect();
    // Each window's start, and its last row's first sort value when it is
    // full.
    let mut starts = Vec::new();
    let mut last_values = Vec::new();
    for (query, window) in live.iter_mut().zip(&windows) {
        let shown = tokio::time::timeout(HANG_GUARD, query.next_inline())
            .await
            .unwrap()
            .unwrap()
            .result
            .unwrap()
            .read;
        starts.push(shown.before.row);
        let full = shown.rows.len() as u64 == window.limit;
        last_values.push(
            full.then(|| shown.rows.last().map(|(_row, key)| key.values()[0].clone())).flatten(),
        );
    }
    let id = grouped_album(5);
    RecordsFixture::new()
        .album(&id, "Album M", None, &[PERSON_B])
        .release(&id, &grouped_release(5))
        .write(&test_records(&db))
        .await;
    let mut holds = Vec::new();
    let mut moves = Vec::new();
    for (window, start) in windows.iter().zip(starts) {
        let read = window_under(&db, sort, group_by_artist, window.clone()).await;
        holds.push(read.rows.iter().any(|(row, _key)| row.album.id == id));
        moves.push(read.before.row != start);
    }
    // The album lands in at most one window: between the first
    // window's one row and the second's start it lands in none.
    assert!(holds.iter().filter(|holds| **holds).count() <= 1, "{sort:?}: {holds:?}");
    let all = window_under(&db, sort, group_by_artist, top(100)).await;
    // The album's first sort value under each artist that lists it.
    let written: Vec<_> = all
        .rows
        .iter()
        .filter(|(row, _key)| row.album.id == id)
        .map(|(_row, key)| key.values()[0].clone())
        .collect();
    let expected: Vec<bool> = windows
        .iter()
        .zip(&last_values)
        .zip(holds.iter().zip(&moves))
        .map(|((window, last), (holds, moves))| {
            let start = window.from.as_ref().map(|key| &key.values()[0]);
            *holds
                || *moves
                || written.iter().any(|value| start == Some(value) || last.as_ref() == Some(value))
        })
        .collect();
    let marked: Vec<bool> = live.iter().map(|query| query.is_marked_for_rerun()).collect();
    if marked != expected {
        wrong.push(format!(
            "{sort:?} grouped {group_by_artist}: reran {marked:?}, but the album is in \
             {holds:?} and moves {moves:?}, and with ties on the first sort column {expected:?}"
        ));
    }
    assert!(wrong.is_empty(), "windows rerun by a write outside them:\n{}", wrong.join("\n"));
}

fn sorted_by(field: BridgeSortField, direction: BridgeSortDirection) -> Vec<BridgeSortCriterion> {
    vec![BridgeSortCriterion { field, direction }]
}

/// Each sort of the grid, flat and grouped by artist, is a test of its own,
/// since each needs a library no earlier write has added an album to.
macro_rules! every_album_sort {
    ($($name:ident: $sort:expr,)*) => {
        $(
            mod $name {
                use super::*;

                #[tokio::test]
                async fn flat() {
                    a_write_reruns_only_the_windows_it_joins_or_moves_under(&$sort, false).await;
                }

                #[tokio::test]
                async fn grouped_by_artist() {
                    a_write_reruns_only_the_windows_it_joins_or_moves_under(&$sort, true).await;
                }
            }
        )*
    };
}

every_album_sort! {
    in_the_default_order: Vec::<BridgeSortCriterion>::new(),
    by_title_ascending: sorted_by(BridgeSortField::Title, BridgeSortDirection::Ascending),
    by_title_descending: sorted_by(BridgeSortField::Title, BridgeSortDirection::Descending),
    by_artist_ascending: sorted_by(BridgeSortField::Artist, BridgeSortDirection::Ascending),
    by_artist_descending: sorted_by(BridgeSortField::Artist, BridgeSortDirection::Descending),
    by_year_ascending: sorted_by(BridgeSortField::Year, BridgeSortDirection::Ascending),
    by_year_descending: sorted_by(BridgeSortField::Year, BridgeSortDirection::Descending),
    by_date_added_ascending: sorted_by(BridgeSortField::DateAdded, BridgeSortDirection::Ascending),
    by_date_added_descending: sorted_by(BridgeSortField::DateAdded, BridgeSortDirection::Descending),
}

/// A write that adds a cover to an album, through the records domain, reruns
/// the window that shows the album, flat and grouped by artist, and no other
/// window.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_cover_written_for_an_album_reruns_only_the_window_showing_it() {
    let sort = [BridgeSortCriterion {
        field: BridgeSortField::Title,
        direction: BridgeSortDirection::Ascending,
    }];
    for group_by_artist in [false, true] {
        let (db, _dir) = grouped_library().await;
        let windows = three_windows(&db, &sort, group_by_artist).await;
        let mut live: Vec<_> = windows
            .iter()
            .map(|window| {
                subscribe_album_window(&db, &sort, group_by_artist, window.clone(), Vec::new())
            })
            .collect();
        for query in &mut live {
            tokio::time::timeout(HANG_GUARD, query.next_inline())
                .await
                .unwrap()
                .unwrap()
                .result
                .unwrap();
        }
        let album = grouped_album(2);
        let mut holds = Vec::new();
        for window in &windows {
            let rows = window_under(&db, &sort, group_by_artist, window.clone()).await.rows;
            holds.push(rows.iter().any(|(row, _key)| row.album.id == album));
        }
        assert_eq!(holds.iter().filter(|holds| **holds).count(), 1, "{holds:?}");

        bae_records::test_fixtures::write_cover(&test_records(&db), &grouped_release(2), "a cover")
            .await;

        let marked: Vec<bool> = live.iter().map(|query| query.is_marked_for_rerun()).collect();
        assert_eq!(marked, holds, "grouped {group_by_artist}");
    }
}
