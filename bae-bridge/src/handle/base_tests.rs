//! Library writes through the bridge object the platforms hold.

/// A handle over a fresh library holding `fixture`, built the way the app
/// builds one.
fn bridge_handle_holding(
    fixture: &bae_app_base::LibraryFixture,
) -> crate::handle::tests::TestHandle {
    bridge_handle_holding_asking(fixture, &bae_catalogs::fake_catalogs::FakeCatalogs::offline())
}

/// [`bridge_handle_holding`] over a library asking `fakes`, the test's own
/// seeded catalogs.
fn bridge_handle_holding_asking(
    fixture: &bae_app_base::LibraryFixture,
    fakes: &bae_catalogs::fake_catalogs::FakeCatalogs,
) -> crate::handle::tests::TestHandle {
    let (runtime, library, root) = crate::handle::tests::fresh_test_library_asking(fakes);
    runtime.block_on(library.manager().write_fixture(fixture)).expect("write the library fixture");
    crate::handle::tests::start_test_handle(runtime, library, root)
}

/// Deleting an album through the handle takes it out of the grid and leaves
/// the other albums; deleting it again is refused, since the library no
/// longer holds it.
#[test]
fn delete_album_takes_the_album_out_of_the_grid() {
    let album = |title: &str| bae_app_base::FixtureAlbum {
        title: title.to_string(),
        artists: vec!["Artist Name".to_string()],
        tracks: bae_app_base::FixtureTracks::OneDisc(vec!["Track Title".to_string()]),
        cover: None,
    };
    let handle = bridge_handle_holding(&bae_app_base::LibraryFixture {
        albums: vec![album("Deleted Album"), album("Kept Album")],
        releases: Vec::new(),
        watched_folders: Vec::new(),
        playing: None,
        playlists: Vec::new(),
        works: Vec::new(),
        track_seconds: 1,
    });
    let list =
        bae_bridge_albums::BridgeAlbumsList::AlbumGrid { sort: Vec::new(), group_by_artist: false };
    let subscription = handle.handle().albums().subscribe_list_view(
        list.clone(),
        bae_bridge_shared::lists::view::BridgeRowsOnScreen {
            first: 0,
            last: 9,
            keeps_top_row: false,
        },
    );
    let counts = handle.handle().albums().subscribe_list_count(list);
    let titles = |value: &bae_bridge_albums::BridgeAlbumsListView| -> Vec<String> {
        let bae_bridge_albums::BridgeAlbumsListRows::Albums { rows } = &value.rows else {
            panic!("the album grid's window holds albums");
        };
        rows.iter().map(|row| row.album.title.clone()).collect()
    };
    let listed =
        handle.handle().runtime.block_on(subscription.clone().next()).expect("album window value");
    assert_eq!(titles(&listed), ["Kept Album", "Deleted Album"]);
    let bae_bridge_albums::BridgeAlbumsListRows::Albums { rows } = &listed.rows else {
        panic!("the album grid's window holds albums");
    };
    let deleted = rows
        .iter()
        .find(|row| row.album.title == "Deleted Album")
        .expect("the album to delete is listed")
        .album
        .id
        .clone();
    let count = handle.handle().runtime.block_on(counts.clone().next()).expect("album count");
    assert_eq!(count.rows, 2);

    // The delete returns once the grid's two pulls took what it changed.
    let changes = handle.handle().library.store().undelivered_changes();
    let ((delete, windows), counted) = handle.handle().runtime.block_on(
        changes.save_while_pulling(
            changes
                .save_while_pulling(handle.handle().albums().delete_album(deleted.clone()), || {
                    subscription.clone().next()
                }),
            || counts.clone().next(),
        ),
    );
    delete.expect("delete the album");
    assert_eq!(titles(windows.last().expect("the window changed")), ["Kept Album"]);
    assert_eq!(counted.last().expect("the count changed").rows, 1);
    let again = handle.handle().runtime.block_on(handle.handle().albums().delete_album(deleted));
    assert!(matches!(again, Err(bae_bridge_shared::BridgeError::Diagnostic { .. })), "{again:?}");
}

/// Setting the cards of the grid's open details marks their rows in the list's
/// view, which keeps its window where it was.
#[test]
fn setting_marked_cards_marks_their_rows_in_the_same_window() {
    let albums = ('A'..='L')
        .map(|letter| bae_app_base::FixtureAlbum {
            title: format!("Album {letter}"),
            artists: vec!["Artist Name".to_string()],
            tracks: bae_app_base::FixtureTracks::OneDisc(vec!["Track Title".to_string()]),
            cover: None,
        })
        .collect();
    let handle = bridge_handle_holding(&bae_app_base::LibraryFixture {
        albums,
        releases: Vec::new(),
        watched_folders: Vec::new(),
        playing: None,
        playlists: Vec::new(),
        works: Vec::new(),
        track_seconds: 1,
    });
    let by_title = bae_bridge_shared::BridgeSortCriterion {
        field: bae_bridge_shared::BridgeSortField::Title,
        direction: bae_bridge_shared::BridgeSortDirection::Ascending,
    };
    let list = bae_bridge_albums::BridgeAlbumsList::AlbumGrid {
        sort: vec![by_title],
        group_by_artist: false,
    };
    // Two rows on screen at position 6: the window starts two rows above them.
    let view = handle.handle().albums().subscribe_list_view(
        list,
        bae_bridge_shared::lists::view::BridgeRowsOnScreen {
            first: 6,
            last: 7,
            keeps_top_row: false,
        },
    );
    let runtime = &handle.handle().runtime;
    let before = runtime.block_on(view.clone().next()).expect("album window value");
    let bae_bridge_albums::BridgeAlbumsListRows::Albums { rows } = &before.rows else {
        panic!("the album grid's window holds albums");
    };
    assert_eq!((before.start, rows[1].album.title.as_str()), (4, "Album F"));
    assert_eq!(before.marked_rows, []);

    let card =
        bae_bridge_albums::BridgeAlbumCard { album_id: rows[1].album.id.clone(), section_id: None };
    view.set_marked_cards(vec![card.clone()]);

    let after = runtime.block_on(view.clone().next()).expect("album window value");
    assert_eq!(
        after.marked_rows,
        [bae_bridge_albums::BridgeAlbumMarkedRow {
            card,
            row: Some(bae_bridge_albums::BridgeAlbumWindowRow { index: 1, section_id: None }),
        }]
    );
    assert_eq!((after.start, after.rows), (before.start, before.rows));
}

/// A merge's picker finds every artist its text matches but the one merged,
/// each as the artist list shows it; merging leaves one artist under the
/// kept name, which an edit then renames.
#[test]
fn a_merge_picker_finds_the_other_artists_and_a_merge_leaves_one() {
    let album = |title: &str, artist: &str| bae_app_base::FixtureAlbum {
        title: title.to_string(),
        artists: vec![artist.to_string()],
        tracks: bae_app_base::FixtureTracks::OneDisc(vec!["Track Title".to_string()]),
        cover: None,
    };
    let fakes = bae_catalogs::fake_catalogs::FakeCatalogs::offline();
    fakes.seed_musicbrainz_artist_absent("mb-record");
    let handle = bridge_handle_holding_asking(
        &bae_app_base::LibraryFixture {
            albums: vec![
                album("First Album", "Artist Name A"),
                album("Second Album", "Artist Name B"),
            ],
            releases: Vec::new(),
            watched_folders: Vec::new(),
            playing: None,
            playlists: Vec::new(),
            works: Vec::new(),
            track_seconds: 1,
        },
        &fakes,
    );
    let runtime = &handle.handle().runtime;
    let artists = || {
        let list = bae_bridge_albums::BridgeAlbumsList::Artists { sort: Vec::new() };
        let view = handle.handle().albums().subscribe_list_view(
            list,
            bae_bridge_shared::lists::view::BridgeRowsOnScreen {
                first: 0,
                last: 9,
                keeps_top_row: false,
            },
        );
        let value = runtime.block_on(view.next()).expect("artist window value");
        let bae_bridge_albums::BridgeAlbumsListRows::Artists { rows } = value.rows else {
            panic!("the artist list's window holds artists");
        };
        rows.into_iter().map(|row| (row.person_id, row.name)).collect::<Vec<_>>()
    };
    let listed = artists();
    let (first, second) = (listed[0].0.clone(), listed[1].0.clone());

    // The finder over everyone shows each person's sections, not a count.
    let people = bae_bridge_people::BridgePeopleList::PersonMerge {
        person_id: first.clone(),
        text: "artist name".to_string(),
    };
    let view = handle
        .handle()
        .people()
        .subscribe_list_view(
            people,
            bae_bridge_shared::lists::view::BridgeRowsOnScreen {
                first: 0,
                last: 9,
                keeps_top_row: false,
            },
        )
        .unwrap();
    let found = runtime.block_on(view.next()).expect("person finder value");
    let bae_bridge_people::BridgePeopleListRows::PersonMerge { rows } = found.rows else {
        panic!("the person finder holds merge candidates");
    };
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].found.artist.person_id, second);
    assert!(matches!(rows[0].sections[..], [bae_bridge_people::BridgePersonSectionKind::Albums]));

    runtime
        .block_on(handle.handle().people().merge_people(
            first.clone(),
            second.clone(),
            bae_bridge_people::BridgeKeptName::Other,
        ))
        .expect("merge the artists");
    // The artist with the smaller id survives the merge.
    let survivor = first.clone().min(second.clone());
    assert_eq!(artists(), [(survivor.clone(), "Artist Name B".to_string())]);

    let edit = |name: &str| bae_bridge_people::BridgePersonEdit {
        name: Some(bae_bridge_people::BridgeNameEdit {
            name: name.to_string(),
            source: Some(bae_bridge_people::BridgePersonSource::Discogs),
        }),
        name_changes: Default::default(),
        added_names: vec!["Other Printed".to_string()],
        texts: vec![bae_bridge_people::BridgeLanguageTextEdit {
            language: "en".to_string(),
            bio: Some(bae_bridge_people::BridgeBioEdit {
                text: "A bio.".to_string(),
                picked: Some(bae_bridge_people::BridgePersonSource::Wikipedia),
            }),
            links: Some(bae_bridge_people::BridgeLinksEdit {
                urls: vec!["https://en.wikipedia.org/wiki/X".to_string()],
                source: Some(bae_bridge_people::BridgePersonSource::Wikipedia),
            }),
        }],
    };
    runtime
        .block_on(handle.handle().people().edit_person(survivor.clone(), edit("Edited Person")))
        .expect("edit the person");
    assert_eq!(artists(), [(survivor.clone(), "Edited Person".to_string())]);
    runtime
        .block_on(handle.handle().people().link_person_catalog_record(
            survivor.clone(),
            bae_bridge_shared::BridgeLookupCatalog::MusicBrainz,
            "mb-record".to_string(),
            None,
        ))
        .expect("link the person's record");
    let again = runtime.block_on(handle.handle().people().link_person_catalog_record(
        survivor.clone(),
        bae_bridge_shared::BridgeLookupCatalog::MusicBrainz,
        "another-record".to_string(),
        None,
    ));
    assert!(again.is_err(), "a second record in a catalog is refused");
    let blank = runtime.block_on(handle.handle().people().edit_person(survivor, edit("  ")));
    assert!(blank.is_err(), "a blank name is refused");
}
