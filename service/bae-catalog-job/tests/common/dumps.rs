//! Made-up dumps, in the formats MusicBrainz and Discogs publish theirs.

use std::fmt::Write as _;
use std::io::Write as _;
use std::path::Path;

/// What kind of thing a made-up MusicBrainz id names.
#[derive(Clone, Copy)]
pub(crate) enum Kind {
    Release = 1,
    Group = 2,
    Artist = 3,
    Label = 4,
    Recording = 5,
    Work = 6,
}

/// The id of the thing of `kind` with the dump's own number `number`.
pub(crate) fn mbid(kind: Kind, number: u32) -> String {
    format!("{:08x}-0000-4000-8000-{number:012x}", kind as u32)
}

/// A made-up MusicBrainz database, as the rows of each table.
#[derive(Default, Clone)]
pub(crate) struct MusicBrainzData {
    rows: std::collections::BTreeMap<&'static str, Vec<String>>,
}

/// The tables of the dump the job reads.
const TABLES: &[&str] = &[
    "release",
    "release_country",
    "release_unknown_country",
    "release_label",
    "label",
    "medium",
    "medium_format",
    "medium_cdtoc",
    "cdtoc",
    "track",
    "recording",
    "artist_credit_name",
    "artist",
    "release_group",
    "url",
    "isrc",
    "l_artist_recording",
    "l_artist_release",
    "l_artist_work",
    "l_recording_work",
    "l_work_work",
    "l_release_url",
    "l_release_group_url",
    "link",
    "link_type",
    "link_attribute",
    "link_attribute_type",
    "link_attribute_credit",
    "link_attribute_text_value",
    "work",
    "work_type",
    "iso_3166_1",
    "release_status",
    "release_packaging",
    "release_gid_redirect",
    "release_group_gid_redirect",
    "area",
];

impl MusicBrainzData {
    /// Add a row whose columns `cells` states by their position in the dump.
    /// Each other column is empty.
    pub(crate) fn row(&mut self, table: &'static str, cells: &[(usize, &str)]) {
        let width = cells.iter().map(|(column, _)| column + 1).max().unwrap_or(0);
        let mut row = vec!["\\N"; width];
        for &(column, value) in cells {
            row[column] = value;
        }
        self.rows.entry(table).or_default().push(row.join("\t"));
    }

    pub(crate) fn artist(&mut self, id: u32, name: &str) {
        let number = id.to_string();
        self.row("artist", &[(0, &number), (1, &mbid(Kind::Artist, id)), (2, name), (3, name)]);
        // Each artist has a credit of its own number.
        self.row("artist_credit_name", &[(0, &number), (1, "0"), (2, &number), (3, name), (4, "")]);
    }

    pub(crate) fn label(&mut self, id: u32, name: &str) {
        let number = id.to_string();
        self.row("label", &[(0, &number), (1, &mbid(Kind::Label, id)), (2, name)]);
    }

    /// A release group and the release of the same number in it, by the
    /// artist `artist`, on the label `label` with a catalog number.
    pub(crate) fn release(&mut self, id: u32, title: &str, artist: u32, label: u32, barcode: &str) {
        let number = id.to_string();
        let artist = artist.to_string();
        let label = label.to_string();
        self.row(
            "release_group",
            &[(0, &number), (1, &mbid(Kind::Group, id)), (2, title), (3, &artist)],
        );
        self.row(
            "release",
            &[
                (0, &number),
                (1, &mbid(Kind::Release, id)),
                (2, title),
                (3, &artist),
                (4, &number),
                (9, barcode),
                (10, ""),
            ],
        );
        let catalog_number = format!("CAT-{id}");
        self.row("release_label", &[(1, &number), (2, &label), (3, &catalog_number)]);
    }

    /// A CD on the release `release` with a Disc ID, and on it one track whose
    /// recording has the number `recording`.
    pub(crate) fn disc(&mut self, release: u32, recording: u32, artist: u32, disc_id: &str) {
        let medium = release.to_string();
        let recording_number = recording.to_string();
        let artist = artist.to_string();
        let title = format!("Track {recording}");
        self.row("medium", &[(0, &medium), (1, &medium), (2, "1"), (3, "1")]);
        self.row("cdtoc", &[(0, &medium), (1, disc_id)]);
        self.row("medium_cdtoc", &[(1, &medium), (2, &medium)]);
        self.row(
            "recording",
            &[
                (0, &recording_number),
                (1, &mbid(Kind::Recording, recording)),
                (2, &title),
                (3, &artist),
            ],
        );
        self.row(
            "track",
            &[
                (2, &recording_number),
                (3, &medium),
                (4, "1"),
                (5, "1"),
                (6, &title),
                (7, &artist),
                (8, "180000"),
                (11, "f"),
            ],
        );
    }

    /// The rows that name kinds, which every dump here has.
    pub(crate) fn kinds(&mut self) {
        self.row("medium_format", &[(0, "1"), (1, "CD")]);
        self.row("release_status", &[(0, "1"), (1, "Official")]);
    }

    /// Write the database as a dump into `folder`.
    pub(crate) fn write(&self, folder: &Path) {
        let file = std::fs::File::create(folder.join("mbdump.tar.bz2")).unwrap();
        let encoder = bzip2::write::BzEncoder::new(file, bzip2::Compression::fast());
        let mut tar = tar::Builder::new(encoder);
        for table in TABLES {
            let mut content = String::new();
            for row in self.rows.get(table).into_iter().flatten() {
                writeln!(content, "{row}").unwrap();
            }
            let mut header = tar::Header::new_gnu();
            header.set_size(content.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            tar.append_data(&mut header, format!("mbdump/{table}"), content.as_bytes()).unwrap();
        }
        tar.into_inner().unwrap().finish().unwrap();
    }
}

fn gzip(path: &Path, content: &str) {
    let file = std::fs::File::create(path).unwrap();
    let mut encoder = flate2::write::GzEncoder::new(file, flate2::Compression::fast());
    encoder.write_all(content.as_bytes()).unwrap();
    encoder.finish().unwrap();
}

/// Write `<master>` and `<release>` elements as Discogs' dump into `folder`.
pub(crate) fn write_discogs(folder: &Path, masters: &str, releases: &str) {
    gzip(&folder.join("discogs_x_masters.xml.gz"), &format!("<masters>\n{masters}\n</masters>\n"));
    gzip(
        &folder.join("discogs_x_releases.xml.gz"),
        &format!("<releases>\n{releases}\n</releases>\n"),
    );
}
