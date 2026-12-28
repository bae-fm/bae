//! The saves of the people and the labels of the library: what a person edits of
//! an artist, the pictures that they keep, what the catalogs give, and two
//! artists or labels that turn out to be one.

use crate::extras::{picture, OTHER_NAME};
use crate::library::{catalogued_master, person, GrownLibrary, MUSICBRAINZ_PERSON};
use bae_catalogs::artist_lists::{ArtistList, ListNext, ListRead, RoleTargetKind, UnresolvedRole};
use bae_catalogs::catalog::{Catalog, LookupCatalog};
use bae_catalogs::credits::ArtistCredit;
use bae_catalogs::musicbrainz::MbArtistSays;
use bae_catalogs::person_fill::{
    BioSource, FetchedPerson, FilledBio, FilledMemberships, FilledText, PersonFill, PersonRecords,
};
use bae_catalogs::person_sources::CatalogMembership;
use bae_import::{Credited, PersonAssignment};
use bae_records::credits::OtherName;
use bae_records::records::person_edit::{
    BioEdit, LanguageTextEdit, LinksEdit, NameChange, NameEdit, PersonEdit, PersonSource,
};
use bae_records::test_fixtures::library::RecordsFixture;
use bae_records::test_fixtures::{labels, test_records};
use bae_records::{KeptName, Records};
use bae_store::EnteredName;
use bae_types::credit_role::{CreditRole, CreditRoleKind, CreditedAs};
use bae_util::test_ids::test_uuid;

/// Run the saves on `library`.
pub(crate) async fn save(library: &GrownLibrary) {
    let records = &test_records(&library.store);
    records.set_sort_language("ja").await.unwrap();
    records.age_name_keys_for_test().await.unwrap();
    records.settle_name_keys().await.unwrap();
    edited(library, records).await;
    pictured(records).await;
    filled(records, &person(), MUSICBRAINZ_PERSON).await;
    merged(records).await;
    catalogued(records).await;
    labelled(library).await;
}

/// The lists of the named person read on: the role that waited resolved,
/// which saves its list; a list read again that the catalog answers less of;
/// a page of another artist's list, with a role to resolve, that list started
/// over, held back and read on; and another cover kept.
async fn catalogued(records: &Records) {
    let roles = ArtistList::MusicBrainzRoles;
    let resolved = vec![catalogued_master(0)];
    records.resolve_roles_for_test(roles, MUSICBRAINZ_PERSON, 1, resolved).await.unwrap();
    let albums = ArtistList::MusicBrainzAlbums;
    records.save_artist_list_for_test(albums, MUSICBRAINZ_PERSON, Vec::new()).await.unwrap();
    let artist = test_uuid("catalogued artist");
    RecordsFixture::new().artist(&artist, "Catalogued Artist").write(records).await;
    link(records, &artist, LookupCatalog::Discogs, "7001").await;
    records.queue_artist_lists_for_test(&artist).await.unwrap();
    let waiting = UnresolvedRole {
        kind: RoleTargetKind::Release,
        id: "release".to_string(),
        role: CreditRole::Kind(CreditRoleKind::Producer),
    };
    let page = ListRead {
        items: vec![catalogued_master(0)],
        unresolved: vec![waiting],
        next: ListNext::From(2),
        ..ListRead::default()
    };
    records.store_list_read_for_test(ArtistList::Discogs, "7001", page).await.unwrap();
    let moved = ListRead { next: ListNext::Start, ..ListRead::default() };
    records.store_list_read_for_test(ArtistList::Discogs, "7001", moved).await.unwrap();
    records.hold_artist_list_for_test(ArtistList::Discogs, "7001", None, false).await.unwrap();
    records.read_every_list_now_for_test().await.unwrap();
    records
        .keep_catalog_cover_for_test("https://example.com/other.jpg", b"a cover".to_vec())
        .await
        .unwrap();
}

fn entered(name: &str) -> EnteredName {
    EnteredName::parse(name).unwrap()
}

/// The named person's name, other names, bio and links changed, while a folder
/// to import credits them by their MusicBrainz id.
async fn edited(library: &GrownLibrary, records: &Records) {
    let folders = &library.folders.library;
    let credit = ArtistCredit {
        musicbrainz_artist_id: Some(MUSICBRAINZ_PERSON.to_string()),
        ..ArtistCredit::named("Credited Person")
    };
    let credits = vec![Credited::plain(PersonAssignment::Credit { credit })];
    folders
        .write(
            folders.scan("Credited")
                + folders.draft("Credited", "Credited Album")
                + folders.credit("Credited", credits),
        )
        .await;
    let text = |bio: &str, urls: Vec<String>| LanguageTextEdit {
        language: "ja".to_string(),
        bio: Some(BioEdit { text: bio.to_string(), picked: Some(PersonSource::Wikipedia) }),
        links: Some(LinksEdit { urls, source: Some(PersonSource::MusicBrainz) }),
    };
    let edit = PersonEdit {
        name: Some(NameEdit {
            name: entered("Renamed Person"),
            source: Some(PersonSource::Discogs),
        }),
        added_names: vec![entered("Added Name")],
        texts: vec![text("A bio.", vec!["https://example.com/person".to_string()])],
        ..PersonEdit::default()
    };
    records.edit_person(&person(), edit).await.unwrap();
    let edit = PersonEdit {
        texts: vec![text("A bio.", vec!["https://example.com/other".to_string()])],
        ..PersonEdit::default()
    };
    records.edit_person(&person(), edit).await.unwrap();
    let change = |name: &str, change| (OtherName::of(name).key, change);
    let edit = PersonEdit {
        name_changes: [
            change(OTHER_NAME, NameChange::Rename(entered("OTHER NAME"))),
            change("Added Name", NameChange::Remove),
        ]
        .into(),
        texts: vec![text("", Vec::new())],
        ..PersonEdit::default()
    };
    records.edit_person(&person(), edit).await.unwrap();
}

/// One more picture of the named person, their main one until it is removed.
async fn pictured(records: &Records) {
    let jpeg = picture(image::ImageFormat::Jpeg);
    let kept = records.keep_person_picture(&person(), jpeg, None).await.unwrap();
    records.set_main_person_picture(&person(), &kept).await.unwrap();
    records.remove_person_picture(&person(), &kept).await.unwrap();
}

/// What the catalogs give `person`, whom MusicBrainz lists as `id`, stored
/// twice, as each lookup of them stores it.
async fn filled(records: &Records, person: &str, id: &str) {
    let member = |id: String| CatalogMembership {
        catalog: LookupCatalog::MusicBrainz,
        name: format!("Member {id}"),
        id,
        instruments: vec!["guitar".to_string()],
    };
    let fill = PersonFill {
        texts: vec![FilledText {
            language: "fr".to_string(),
            bio: Some(FilledBio { text: "A bio.".to_string(), source: BioSource::Discogs }),
            links: vec![format!("https://example.com/{id}")],
        }],
        memberships: FilledMemberships {
            members: Some(vec![member(format!("{id}-member"))]),
            bands: Some(vec![member(format!("{id}-band"))]),
        },
        says: Some(MbArtistSays { country: Some("FR".to_string()), ..MbArtistSays::default() }),
        other_names: vec![format!("Other {id}")],
    };
    for id in [format!("{id}-member"), format!("{id}-band")] {
        let artist = test_uuid(&id);
        RecordsFixture::new().artist(&artist, &format!("Member {id}")).write(records).await;
        link(records, &artist, LookupCatalog::MusicBrainz, &id).await;
    }
    for _ in 0..2 {
        records.fill_person_for_test(person, fill.clone()).await;
    }
    // A linked artist is queued: a download that a source keeps waiting, their
    // page opening, which asks about them at once, then a download that gets
    // everything, then a second record, which queues them again.
    let linked = format!("{id}-member");
    let artist = test_uuid(&linked);
    let asked = PersonRecords { musicbrainz: Some(linked.clone()), discogs: None };
    let given = PersonFill {
        texts: fill.texts.clone(),
        other_names: fill.other_names.clone(),
        ..PersonFill::default()
    };
    let fetched =
        |unanswered| FetchedPerson { fill: given.clone(), unanswered, ..FetchedPerson::default() };
    records.store_download_for_test(&artist, asked.clone(), fetched(true)).await;
    records.queue_opened_person_for_test(&artist).await;
    records.store_download_for_test(&artist, asked.clone(), fetched(false)).await;
    link(records, &artist, LookupCatalog::Discogs, &linked).await;
    // The backoffs that have passed end; then a source does not answer about
    // that person again, MusicBrainz keeps their download waiting, and the
    // next opening forgets both waits.
    records.end_due_retries_for_test(i64::MAX).await;
    let unanswered = FetchedPerson { unanswered: true, ..FetchedPerson::default() };
    let asked = PersonRecords { musicbrainz: Some(linked), discogs: None };
    records.store_download_for_test(&artist, asked, unanswered).await;
    records.set_musicbrainz_busy_for_test(&artist).await;
    records.forget_download_waits_for_test().await;
}

async fn link(records: &Records, person: &str, catalog: LookupCatalog, id: &str) {
    records.link_person_catalog_record(person, catalog, id).await.unwrap();
}

/// Three artists, each credited in each way that the library credits one under
/// a printed name of their own, merged into one in two merges, and the names
/// that their credits print changed.
async fn merged(records: &Records) {
    let mut people: Vec<String> =
        (0..3).map(|number| test_uuid(&format!("merged person {number}"))).collect();
    // A merge keeps the artist with the smaller id, so the second merge
    // absorbs the artist that the first one kept.
    people.sort();
    let [kept, between, absorbed] = people.as_slice() else { unreachable!() };
    let [album, release, track, work] =
        ["album", "release", "track", "work"].map(|row| test_uuid(&format!("merged {row}")));
    let credited: Vec<&str> = people.iter().map(String::as_str).collect();
    let role = || (Catalog::MusicBrainz, CreditedAs::of(CreditRoleKind::Producer));
    let mut fixture = RecordsFixture::new();
    for (number, person) in people.iter().enumerate() {
        fixture = fixture.artist(person, &format!("Merged Person {number}"));
    }
    fixture = fixture
        .album(&album, "Merged Album", None, &credited)
        .release(&album, &release)
        .tracks(&release, &[(&track, "Merged Track")])
        .track_credits(&track, &credited)
        .work(&work, "Merged Work")
        .work(&test_uuid("merged part"), "Merged Part")
        .part(&work, &test_uuid("merged part"))
        .performs(&track, &work);
    for (number, person) in people.iter().enumerate() {
        fixture = fixture
            .composer(&work, person)
            .release_role(
                &test_uuid(&format!("merged release role {number}")),
                &release,
                person,
                role(),
            )
            .track_role(&test_uuid(&format!("merged track role {number}")), &track, person, role());
    }
    // The credits of the artist absorbed first print the artist's own name,
    // which the merge makes one of the names that credits print.
    let printed = |person: &str| {
        let number = people.iter().position(|merged| merged == person).unwrap();
        (person != absorbed).then(|| OtherName::of(&format!("Printed Person {number}")))
    };
    fixture = fixture.edit(|rows| {
        rows.album_people.iter_mut().for_each(|row| row.credit = printed(&row.person_id));
        rows.track_people.iter_mut().for_each(|row| row.credit = printed(&row.person_id));
        rows.work_people.iter_mut().for_each(|row| row.credit = printed(&row.person_id));
        rows.release_person_roles.iter_mut().for_each(|row| row.credit = printed(&row.person_id));
        rows.track_person_roles.iter_mut().for_each(|row| row.credit = printed(&row.person_id));
    });
    fixture.write(records).await;
    link(records, between, LookupCatalog::Discogs, "9001").await;
    link(records, absorbed, LookupCatalog::MusicBrainz, "mb-absorbed").await;
    filled(records, absorbed, "mb-absorbed").await;
    let jpeg = picture(image::ImageFormat::Jpeg);
    records.keep_person_picture(absorbed, jpeg, None).await.unwrap();

    records.merge_people(absorbed, between, KeptName::Other).await.unwrap();
    records.merge_people(kept, between, KeptName::Other).await.unwrap();
    for name in ["Printed Person 0", "Merged Person 2"] {
        let renamed = NameChange::Rename(entered(&format!("{name} Renamed")));
        let edit = PersonEdit {
            name_changes: [(OtherName::of(name).key, renamed)].into(),
            ..PersonEdit::default()
        };
        records.edit_person(kept, edit).await.unwrap();
    }
}

/// Labels that releases name, those that two devices gave one catalog id, which
/// the next release that names it merges, and a label that takes an id.
async fn labelled(library: &GrownLibrary) {
    let store = &library.store;
    labels::add_label(store, "Label Name", None, None).await;
    labels::add_label(store, "Label Name", Some("mb-label"), None).await;
    labels::add_label(store, "Label Name Two", None, Some("7190")).await;
    labels::add_label(store, "Label Name", Some("mb-label"), Some("7190")).await;
    let mut held = ["first", "second", "third"].map(|label| test_uuid(&format!("{label} label")));
    // A merge keeps the label with the smaller id, so the second merge absorbs
    // the label that the first one kept.
    held.sort();
    let [kept, between, absorbed] = &held;
    for ids in [vec![absorbed, between], vec![kept]] {
        for id in ids {
            labels::plant_label(store, id, "Shared Label", "9100").await;
        }
        labels::add_label(store, "Shared Label", None, Some("9100")).await;
    }
}
