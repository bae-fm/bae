use super::*;

// ── Artist credits resolve against the library when the import commits ─────
//
// Two folders credit an artist named "Artist Name": "Album One" is picked from
// a Discogs release that names it with its Discogs id, and "Album Two" carries
// only file tags naming it. Only a catalog id names a library artist for a
// credit, so whichever commits first, the library ends with two artists of
// that name, and only the Discogs one holds the id.

/// The Discogs artist every `discogs_test_release` credits.
const DISCOGS_ARTIST_FIXTURE: &str = "discogs-artist-1";

/// A folder whose release is picked from a seeded Discogs release by "Artist
/// Name".
fn discogs_album_folder(
    f: &ImportFixture,
    dir_name: &str,
    title: &str,
) -> (std::path::PathBuf, bae_import::test_imports::DraftSource) {
    picked_album_folder(f, dir_name, discogs_release(title, &["Track One"]))
}

/// A folder whose release is picked from `release`, seeded as Discogs' answer.
fn picked_album_folder(
    f: &ImportFixture,
    dir_name: &str,
    release: DiscogsRelease,
) -> (std::path::PathBuf, bae_import::test_imports::DraftSource) {
    let release_key = f.fakes.seed_discogs_test_release(release);
    let dir = f.temp.path().join(dir_name);
    f.temp.create_folder(&dir);
    generate_album_files(&f.temp, &dir, &["01 Track One.flac"]);
    (dir, bae_import::test_imports::discogs_release(release_key))
}

/// A folder whose only metadata is its files' tags, crediting `artist`.
fn tagged_album_folder(
    f: &ImportFixture,
    dir_name: &str,
    title: &str,
    artist: &str,
) -> std::path::PathBuf {
    let dir = f.temp.path().join(dir_name);
    f.temp.create_folder(&dir);
    generate_tagged_album_files(
        &f.temp,
        &dir,
        title,
        artist,
        None,
        &[TaggedTrack { filename: "01.flac", title: "Track One", track_number: 1 }],
    );
    dir
}

async fn import_and_wait(
    f: &ImportFixture,
    dir: std::path::PathBuf,
    provenance: bae_import::test_imports::DraftSource,
) -> (String, String) {
    let import_id = coven::IdSource::new_id(&coven::UuidIds).to_string();
    f.handle
        .send_command(bae_import::test_imports::folder_import(&import_id, dir, provenance))
        .await
        .unwrap();
    let mut progress_rx = f.handle.subscribe_import(import_id);
    bae_import::test_imports::wait_for_import_complete(&mut progress_rx).await
}

/// The artist the album's first credit names.
async fn album_person_id(f: &ImportFixture, album_id: &str) -> String {
    f.library
        .records()
        .get_people_for_album(album_id)
        .await
        .unwrap()
        .first()
        .expect("the imported album's first credit")
        .artist
        .id
        .clone()
}

fn library_person(name: &str, discogs_artist_id: Option<&str>) -> bae_records::DbPerson {
    bae_records::DbPerson {
        id: coven::IdSource::new_id(&coven::UuidIds).to_string(),
        name: name.to_string(),
        sort_name: None,
        discogs_artist_id: discogs_artist_id.map(str::to_string),
        musicbrainz_artist_id: None,
        created_at: time::UtcDateTime::now(),
    }
}

/// The library's artists named "Artist Name" after a catalog album and a
/// tagged album import: the catalog one holds the Discogs id, the tagged one
/// has none, and each album credits its own.
async fn assert_one_person_each(f: &ImportFixture, catalog_album: &str, tagged_album: &str) {
    let artists = f.library.records().people_going_by("Artist Name").await.unwrap();
    assert_eq!(artists.len(), 2, "an artist each, got {artists:?}");
    let catalog_artist = album_person_id(f, catalog_album).await;
    let tagged_artist = album_person_id(f, tagged_album).await;
    assert_ne!(catalog_artist, tagged_artist);
    for artist in &artists {
        let expected = (artist.id == catalog_artist)
            .then(|| bae_catalogs::test_releases::discogs_fixture_id(DISCOGS_ARTIST_FIXTURE));
        assert_eq!(artist.discogs_artist_id, expected, "{artist:?}");
    }
}

#[tokio::test]
async fn a_tagged_album_after_a_catalog_album_makes_its_own_artist() {
    bae_util::test_logs::install();
    let f = ImportFixture::new().await;
    let (catalog_dir, catalog) = discogs_album_folder(&f, "album-one", "Album One");
    let tagged_dir = tagged_album_folder(&f, "album-two", "Album Two", "Artist Name");

    let (_, catalog_album) = import_and_wait(&f, catalog_dir, catalog).await;
    let (_, tagged_album) =
        import_and_wait(&f, tagged_dir, bae_import::test_imports::DraftSource::FileTags).await;

    assert_one_person_each(&f, &catalog_album, &tagged_album).await;
}

#[tokio::test]
async fn a_catalog_album_after_a_tagged_album_leaves_the_tagged_artist_as_it_is() {
    bae_util::test_logs::install();
    let f = ImportFixture::new().await;
    let (catalog_dir, catalog) = discogs_album_folder(&f, "album-one", "Album One");
    let tagged_dir = tagged_album_folder(&f, "album-two", "Album Two", "Artist Name");

    let (_, tagged_album) =
        import_and_wait(&f, tagged_dir, bae_import::test_imports::DraftSource::FileTags).await;
    let (_, catalog_album) = import_and_wait(&f, catalog_dir, catalog).await;

    assert_one_person_each(&f, &catalog_album, &tagged_album).await;
}

#[tokio::test]
async fn two_albums_queued_together_make_an_artist_each() {
    bae_util::test_logs::install();
    let f = ImportFixture::new().await;
    let (catalog_dir, catalog) = discogs_album_folder(&f, "album-one", "Album One");
    let tagged_dir = tagged_album_folder(&f, "album-two", "Album Two", "Artist Name");

    let catalog_import = coven::IdSource::new_id(&coven::UuidIds).to_string();
    let tagged_import = coven::IdSource::new_id(&coven::UuidIds).to_string();
    let mut catalog_rx = f.handle.subscribe_import(catalog_import.clone());
    let mut tagged_rx = f.handle.subscribe_import(tagged_import.clone());
    f.handle
        .send_command(bae_import::test_imports::folder_import(
            &catalog_import,
            catalog_dir,
            catalog,
        ))
        .await
        .unwrap();
    f.handle
        .send_command(bae_import::test_imports::folder_import(
            &tagged_import,
            tagged_dir,
            bae_import::test_imports::DraftSource::FileTags,
        ))
        .await
        .unwrap();
    let (_, catalog_album) =
        bae_import::test_imports::wait_for_import_complete(&mut catalog_rx).await;
    let (_, tagged_album) =
        bae_import::test_imports::wait_for_import_complete(&mut tagged_rx).await;

    assert_one_person_each(&f, &catalog_album, &tagged_album).await;
}

/// Two library artists share the name, and a credit with no catalog id never
/// names a library artist: the import makes a new artist.
#[tokio::test]
async fn a_name_two_library_artists_share_imports_as_a_new_artist() {
    bae_util::test_logs::install();
    let f = ImportFixture::new().await;
    let first = library_person("Artist Name", None);
    let second = library_person("Artist Name", Some("discogs-other"));
    f.library.manager().insert_person(&first).await.unwrap();
    f.library.manager().insert_person(&second).await.unwrap();
    let tagged_dir = tagged_album_folder(&f, "album-two", "Album Two", "Artist Name");

    let (_, album) =
        import_and_wait(&f, tagged_dir, bae_import::test_imports::DraftSource::FileTags).await;

    let album_person = album_person_id(&f, &album).await;
    assert_ne!(album_person, first.id);
    assert_ne!(album_person, second.id);
    assert_eq!(f.library.records().people_going_by("Artist Name").await.unwrap().len(), 3);
}

/// A library artist of the same name that holds a different Discogs id is a
/// different artist.
#[tokio::test]
async fn a_library_artist_with_another_discogs_id_is_not_the_credit() {
    bae_util::test_logs::install();
    let f = ImportFixture::new().await;
    let other = library_person("Artist Name", Some("discogs-other"));
    f.library.manager().insert_person(&other).await.unwrap();
    let (catalog_dir, catalog) = discogs_album_folder(&f, "album-one", "Album One");

    let (_, album) = import_and_wait(&f, catalog_dir, catalog).await;

    let album_person = album_person_id(&f, &album).await;
    assert_ne!(album_person, other.id);
    let unchanged = f.library.records().find_person_by_id(&other.id).await.unwrap().unwrap();
    assert_eq!(unchanged.discogs_artist_id.as_deref(), Some("discogs-other"));
    assert_eq!(f.library.records().people_going_by("Artist Name").await.unwrap().len(), 2);
}

#[tokio::test]
async fn a_credit_never_meets_a_library_artist_by_its_name_however_it_is_cased_or_accented() {
    bae_util::test_logs::install();
    let f = ImportFixture::new().await;
    let existing = library_person("artist name", None);
    f.library.manager().insert_person(&existing).await.unwrap();
    let accented_dir = tagged_album_folder(&f, "album-two", "Album Two", "Ärtist Name");
    let cased_dir = tagged_album_folder(&f, "album-three", "Album Three", "ARTIST NAME");

    let (_, accented) =
        import_and_wait(&f, accented_dir, bae_import::test_imports::DraftSource::FileTags).await;
    let (_, cased) =
        import_and_wait(&f, cased_dir, bae_import::test_imports::DraftSource::FileTags).await;

    let accented_person = album_person_id(&f, &accented).await;
    let cased_person = album_person_id(&f, &cased).await;
    assert_ne!(accented_person, existing.id);
    assert_ne!(cased_person, existing.id);
    assert_ne!(accented_person, cased_person, "each import is its own write");
    assert_eq!(f.library.records().people_going_by("Artist Name").await.unwrap().len(), 3);
}

// ── The pane reads each credit against the library live ─────────────────────

/// The one live query an open import pane reads its candidate's album artists
/// through.
type PaneQuery = coven::ReconfigurableLiveQuery<
    Option<bae_import::CandidateKey>,
    Option<bae_import::ArtistField>,
    bae_import::ImportError,
>;

/// A watched folder of tagged files, scanned and read as its own tags, whose
/// pane is open on its one live subscription.
async fn open_tagged_pane(
    f: &ImportFixture,
    dir: &std::path::Path,
) -> (bae_import::CandidateKey, PaneQuery) {
    let key = bae_import::CandidateKey::folder(dir);
    f.handle.add_watched_folder(dir.to_path_buf()).await.unwrap();
    f.handle.refresh_watched_folder(dir.to_path_buf()).await.unwrap();
    f.handle.select_candidate_file_tags(key.clone()).await.unwrap();
    let pane = f.handle.follow_candidate_album_artists_for_test(Some(key.clone()));
    (key, pane)
}

/// How the pane's read says the draft's one album artist stands to the
/// library, waiting through its values until `accept` admits one.
async fn next_standing(
    pane: &mut PaneQuery,
    mut accept: impl FnMut(&bae_import::PersonStanding) -> bool,
) -> bae_import::PersonStanding {
    tokio::time::timeout(HANG_GUARD, async {
        loop {
            let field = pane
                .next_inline()
                .await
                .expect("the query stays open")
                .result
                .expect("the pane reads");
            let Some(field) = field else {
                continue;
            };
            let [credit] = field.credits.as_slice() else {
                panic!("the album credits one artist, got {field:?}");
            };
            if accept(&credit.standing) {
                return credit.standing.clone();
            }
        }
    })
    .await
    .expect("the pane reads the credit as expected")
}

/// The pane of a tagged album shows its artist as new, with nobody suggested;
/// the moment a catalog album by an artist of that name commits, the same open
/// subscription suggests that library artist and still reads the credit as
/// new, and importing the tagged album makes another artist: a credit with no
/// catalog id never names a library artist by its name.
#[tokio::test]
async fn an_open_pane_suggests_a_library_artist_of_its_name_when_another_import_commits() {
    bae_util::test_logs::install();
    let f = ImportFixture::new().await;
    let (catalog_dir, catalog) = discogs_album_folder(&f, "album-one", "Album One");
    let tagged_dir = tagged_album_folder(&f, "album-two", "Album Two", "Artist Name");
    let (tagged_key, mut pane) = open_tagged_pane(&f, &tagged_dir).await;

    next_standing(&mut pane, |standing| {
        *standing == bae_import::PersonStanding::New { suggested: None }
    })
    .await;

    let (_, catalog_album) = import_and_wait(&f, catalog_dir, catalog).await;
    let catalog_artist = album_person_id(&f, &catalog_album).await;

    let standing = next_standing(&mut pane, |standing| {
        matches!(standing, bae_import::PersonStanding::New { suggested } if suggested.is_some())
    })
    .await;
    let bae_import::PersonStanding::New { suggested: Some(suggested) } = standing else {
        unreachable!("the wait accepts only a new credit with suggestions")
    };
    assert_eq!(
        suggested.iter().map(|person| person.artist.person_id.as_str()).collect::<Vec<_>>(),
        [catalog_artist.as_str()]
    );

    let import_id = f.handle.start_import(&tagged_key).await.unwrap().expect_queued();
    let mut progress_rx = f.handle.subscribe_import(import_id);
    let (_, tagged_album) =
        bae_import::test_imports::wait_for_import_complete(&mut progress_rx).await;

    let artists = f.library.records().people_going_by("Artist Name").await.unwrap();
    assert_eq!(artists.len(), 2, "the tagged credit made its own artist, got {artists:?}");
    assert_ne!(album_person_id(&f, &tagged_album).await, catalog_artist);
}

/// Two library artists share the credit's name: the pane reads the credit as
/// new and suggests both to pick from, and imports it as a new artist if
/// nobody picks.
#[tokio::test]
async fn a_pane_suggests_the_library_artists_of_a_credit_s_name() {
    bae_util::test_logs::install();
    let f = ImportFixture::new().await;
    let first = library_person("Artist Name", None);
    let second = library_person("Artist Name", Some("discogs-other"));
    f.library.manager().insert_person(&first).await.unwrap();
    f.library.manager().insert_person(&second).await.unwrap();
    let tagged_dir = tagged_album_folder(&f, "album-two", "Album Two", "Artist Name");
    let (_, mut pane) = open_tagged_pane(&f, &tagged_dir).await;

    let standing = next_standing(&mut pane, |_| true).await;

    let bae_import::PersonStanding::New { suggested: Some(suggested) } = standing else {
        panic!("expected the credit to be new, with suggestions, got {standing:?}");
    };
    let mut offered: Vec<_> = suggested.into_iter().map(|person| person.artist.person_id).collect();
    offered.sort();
    let mut expected = vec![first.id, second.id];
    expected.sort();
    assert_eq!(offered, expected);
}

/// A Discogs album credit printing an artist name variation and a join
/// imports as stated: the album prints the variation and the join, and the
/// credit links the artist by its own name.
#[tokio::test]
async fn a_discogs_credit_imports_with_its_printed_name_and_join() {
    bae_util::test_logs::install();
    let f = ImportFixture::new().await;
    let mut release = discogs_release("Album Credited", &["Track One"]);
    release.artists = vec![
        bae_catalogs::discogs::DiscogsArtist {
            anv: Some("A Variation".to_string()),
            join: Some("&".to_string()),
            ..bae_catalogs::test_releases::discogs_artist("discogs-artist-a", "Artist A")
        },
        bae_catalogs::test_releases::discogs_artist("discogs-artist-b", "Artist B"),
    ];
    let release_key = f.fakes.seed_discogs_test_release(release);
    let dir = f.temp.path().join("album-credited");
    f.temp.create_folder(&dir);
    generate_album_files(&f.temp, &dir, &["01 Track One.flac"]);

    let (_, album_id) =
        import_and_wait(&f, dir, bae_import::test_imports::discogs_release(release_key)).await;

    let credits = f.library.records().get_people_for_album(&album_id).await.unwrap();
    assert_eq!(bae_records::credits::library_line(&credits).plain_text(), "A Variation & Artist B");
    assert_eq!(credits[0].artist.name, "Artist A");
    assert_eq!(credits[0].printed(), "A Variation");
}

/// Imports two releases, each crediting its own name with no Discogs id as
/// `credit` states it, and checks that the library has an artist for each.
async fn assert_two_names_with_no_id_make_two_artists(credit: fn(&mut DiscogsRelease, &str)) {
    bae_util::test_logs::install();
    let f = ImportFixture::new().await;
    let names = ["First Name", "Second Name"];
    for (dir_name, name) in ["album-one", "album-two"].into_iter().zip(names) {
        let mut release = discogs_release(name, &["Track One"]);
        credit(&mut release, name);
        let (dir, source) = picked_album_folder(&f, dir_name, release);
        import_and_wait(&f, dir, source).await;
    }

    let mut made = Vec::new();
    for name in names {
        let artists = f.library.records().people_going_by(name).await.unwrap();
        assert_eq!(artists.len(), 1, "an artist named {name}, got {artists:?}");
        made.extend(artists);
    }
    assert_ne!(made[0].id, made[1].id, "one artist goes by both names: {made:?}");
    assert!(made.iter().all(|artist| artist.discogs_artist_id.is_none()), "{made:?}");
}

#[tokio::test]
async fn two_main_credits_with_no_discogs_id_make_an_artist_each() {
    assert_two_names_with_no_id_make_two_artists(|release, name| {
        release.artists = vec![bae_catalogs::discogs::DiscogsArtist {
            id: None,
            name: name.to_string(),
            anv: None,
            join: None,
        }];
    })
    .await;
}

#[tokio::test]
async fn two_role_credits_with_no_discogs_id_make_an_artist_each() {
    assert_two_names_with_no_id_make_two_artists(|release, name| {
        release.extraartists = Some(vec![bae_catalogs::discogs::DiscogsRoleArtist {
            id: None,
            name: name.to_string(),
            role: "Producer".to_string(),
            credited_name: None,
            tracks: None,
        }]);
    })
    .await;
}
