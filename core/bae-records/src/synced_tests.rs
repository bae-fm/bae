use super::*;
use coven::Binding;
use std::collections::BTreeSet;

#[test]
fn library_declarations_match_the_store_audience_and_file_contract() {
    let tables = synced_tables();
    let names: BTreeSet<_> = tables.iter().map(SyncedTable::name).collect();
    assert_eq!(
        names,
        BTreeSet::from([
            "people",
            "person_merges",
            "person_names",
            "albums",
            "album_people",
            "releases",
            "release_records",
            "release_mediums",
            "release_media",
            "release_barcodes",
            "release_discogs_details",
            "labels",
            "label_merges",
            "release_labels",
            "tracks",
            "track_people",
            "works",
            "work_people",
            "work_parts",
            "track_works",
            "release_person_roles",
            "track_person_roles",
            "release_files",
            "audio_formats",
            "audio_format_segments",
            "audio_segment_scrub_points",
            "carved_tracks",
            "covers",
            "release_file_previews",
            "release_embedded_pictures",
            "release_embedded_picture_files",
            "person_images",
            "person_main_pictures",
            "person_descriptions",
            "person_texts",
            "person_links",
            "person_members",
            "person_data_downloaded",
            "artist_list_items",
            "artist_list_sections",
            "artist_lists_saved",
            "lacked_albums",
            "lacked_album_records",
            "lacked_album_tracks",
            "lacked_album_credits",
            "lacked_album_works",
            "lacked_album_work_people",
            "lacked_works",
            "lacked_work_people",
            "lacked_work_parts",
            "catalog_covers",
        ])
    );
    for table in &tables {
        let shared = matches!(
            table.name(),
            "people"
                | "person_merges"
                | "person_names"
                | "albums"
                | "release_records"
                | "labels"
                | "label_merges"
                | "works"
                | "work_people"
                | "work_parts"
                | "covers"
                | "release_file_previews"
                | "person_main_pictures"
                | "person_descriptions"
                | "person_texts"
                | "person_members"
                | "person_data_downloaded"
                | "artist_list_items"
                | "artist_list_sections"
                | "artist_lists_saved"
                | "lacked_albums"
                | "lacked_album_records"
                | "lacked_album_tracks"
                | "lacked_album_credits"
                | "lacked_album_works"
                | "lacked_album_work_people"
                | "lacked_works"
                | "lacked_work_people"
                | "lacked_work_parts"
                | "catalog_covers"
        );
        assert_eq!(
            table.identity(),
            if shared { &RowIdentity::SharedKey } else { &RowIdentity::IndependentUuid }
        );
        let keys: &[&str] = match table.name() {
            "person_names" => &["person_id", "name_key"],
            "person_texts" => &["person_id", "language"],
            "person_members" => &["band_id", "member_id"],
            "audio_segment_scrub_points" => &["audio_format_segment_id"],
            "carved_tracks" => &["track_id"],
            "release_embedded_picture_files" => &["picture_id", "release_file_id"],
            // A track's medium is named with its release, so the key includes both.
            "release_mediums" => &["id", "release_id"],
            "artist_list_items" => &["list_key", "artist_key", "item_key"],
            "artist_list_sections" => {
                &["list_key", "artist_key", "item_key", "section", "role", "role_words"]
            }
            "artist_lists_saved" => &["list_key", "artist_key"],
            "lacked_albums" => &["item_key"],
            "lacked_album_records" => &["item_key", "catalog"],
            "lacked_album_tracks" => &["item_key", "track"],
            "lacked_album_credits" => &["item_key", "ordinal"],
            "lacked_album_works" => &["item_key", "track", "position"],
            "lacked_album_work_people" => &["item_key", "work_key", "position"],
            "lacked_works" => &["work_key"],
            "lacked_work_people" | "lacked_work_parts" => &["work_key", "position"],
            "catalog_covers" => &["url"],
            _ => &["id"],
        };
        assert_eq!(table.get_key_columns(), keys);
        assert_eq!(table.get_audience_column(), None);
        assert_eq!(table.get_audience_from(), None);
        assert_eq!(table.write_permission(), coven::WritePermission::Anyone, "{}", table.name());
        let columns: Vec<(&str, &Binding, bool)> = table
            .file_columns()
            .iter()
            .map(|column| (column.column(), column.binding(), column.is_write_once()))
            .collect();
        let bound = Binding::Bound { limit: coven::BOUND_FILE_LIMIT };
        let browse_bound = Binding::Bound { limit: 4 * 1024 * 1024 };
        let large_bound = Binding::Bound { limit: 16 * 1024 * 1024 };
        let expected: &[(&str, &Binding, bool)] = match table.name() {
            "release_files" => &[("file", &Binding::Trailing, false)],
            "person_images" | "release_file_previews" | "catalog_covers" => {
                &[("file", &bound, false)]
            }
            "release_embedded_pictures" => {
                &[("preview_file", &bound, false), ("original_file", &Binding::Trailing, false)]
            }
            "covers" => &[
                ("browse_file", &browse_bound, false),
                ("large_file", &large_bound, false),
                ("original_file", &Binding::Trailing, false),
            ],
            _ => &[],
        };
        assert_eq!(columns, expected, "{}", table.name());
    }
    let declared = namespaces();
    let namespaces: Vec<(&str, &Provenance, u64)> = declared
        .iter()
        .map(|namespace| (namespace.name(), namespace.kind(), namespace.cache_budget()))
        .collect();
    assert_eq!(
        namespaces,
        [
            (
                RELEASE_FILES_NAMESPACE,
                &Provenance::UserProvided,
                crate::CacheLimit::DEFAULT.bytes()
            ),
            (COVER_BROWSE_NAMESPACE, &Provenance::AppProvided, 1024 * 1024 * 1024),
            (COVER_LARGE_NAMESPACE, &Provenance::AppProvided, 1024 * 1024 * 1024),
            (COVER_ORIGINALS_NAMESPACE, &Provenance::AppProvided, 512 * 1024 * 1024),
            (RELEASE_PREVIEWS_NAMESPACE, &Provenance::AppProvided, 1024 * 1024 * 1024),
            (EMBEDDED_PICTURES_NAMESPACE, &Provenance::AppProvided, 512 * 1024 * 1024),
            (PERSON_IMAGES_NAMESPACE, &Provenance::AppProvided, 256 * 1024 * 1024),
            (CATALOG_COVERS_NAMESPACE, &Provenance::AppProvided, 256 * 1024 * 1024),
        ]
    );
    assert_eq!(
        tables.iter().find(|t| t.name() == "covers").unwrap().identity(),
        &RowIdentity::SharedKey
    );
}

/// Tables of this crate's parts of the schema whose rows never leave this
/// device. A table the parts create is either declared in `synced_tables()` or
/// named here, so a new table is a decision rather than a row that silently
/// stays on one device.
const DEVICE_LOCAL_TABLES: &[&str] = &[
    // The artist each artist shows as, kept from the artists and their
    // merges by local triggers.
    "person_shown_as",
    // The label each label shows as, kept the same way from the labels and
    // their merges.
    "label_shown_as",
    // Where each release's files are on this device, kept from them and
    // coven's records by local triggers.
    "release_storage",
    // The language this device orders names in, and the version of the
    // collation data its name keys were written with.
    "name_sort",
    // What this device's last fetch for a release's gallery found: any device
    // can fetch, so each keeps its own (spec A.8).
    "release_cover_fetch",
    "release_cover_entry",
    // The people whose data this device is still to download: the device
    // that wrote their credit downloads it (spec §2.3).
    "person_download_queue",
    // What this device's downloads gave a queued person, which only the
    // device that downloads them reads.
    "person_download_parts",
    // The people this device has had to download data for since none was
    // left, which its Activity panel counts.
    "person_download_batch",
    // The catalogs' lists of a person's albums and works that this device is
    // reading, the roles it has still to resolve to albums, and the rows its
    // read in progress has answered. What a read saves syncs (spec §2.3).
    "artist_list_queue",
    // How many entries each list of an open batch has and how many this
    // device has fetched, which its person pages' ring fills with (spec §2.3).
    "artist_list_batch",
    "artist_list_unresolved",
    "artist_list_seen",
    // The album the library holds of each listed row, which each device works
    // out from its own rows.
    "artist_list_item_held",
    // The albums and works the library lacks whose page this device's last
    // read did not keep, with why and, for an album, the catalog that failed:
    // the open page on this device says it (spec §2.3).
    "lacked_album_failures",
    "lacked_work_failures",
];

#[test]
fn every_schema_table_is_synced_or_declared_device_local() {
    let create =
        regex::Regex::new(r"(?m)^\s*CREATE (?:VIRTUAL )?TABLE (?:IF NOT EXISTS )?(\w+)").unwrap();
    let schema: BTreeSet<&str> = bae_store::Schema::new(&[crate::SCHEMA_PARTS])
        .sql()
        .flat_map(|sql| create.captures_iter(sql))
        .map(|captures| captures.get(1).unwrap().as_str())
        .collect();
    let tables = bae_store::Schema::new(&[crate::SCHEMA_PARTS]).synced_tables();
    let synced: BTreeSet<&str> = tables.iter().map(SyncedTable::name).collect();
    let local: BTreeSet<&str> = DEVICE_LOCAL_TABLES.iter().copied().collect();
    assert_eq!(local.len(), DEVICE_LOCAL_TABLES.len(), "a device-local table is listed twice");
    let undeclared: Vec<_> =
        schema.iter().filter(|table| !synced.contains(*table) && !local.contains(*table)).collect();
    assert!(
        undeclared.is_empty(),
        "tables neither synced nor listed as device-local: {undeclared:?}"
    );
    let both: Vec<_> = synced.intersection(&local).collect();
    assert!(both.is_empty(), "tables both synced and device-local: {both:?}");
    let missing: Vec<_> = synced.union(&local).filter(|table| !schema.contains(*table)).collect();
    assert!(missing.is_empty(), "declared tables the schema doesn't create: {missing:?}");
}
