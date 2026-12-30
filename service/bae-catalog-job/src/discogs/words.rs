//! What a search finds a release by.

use super::xml::Element;
use bae_catalog_service::text;
use bae_types::discogs_name::without_suffix;

#[derive(Default)]
pub(super) struct Words {
    pub(super) title: Vec<String>,
    /// The words of the release's own artists' names, each once.
    pub(super) artist: Vec<String>,
    /// The words of its tracks' artists' names, each once. Discogs matches an
    /// artist anywhere on a release, so a compilation is found by an artist on
    /// one of its tracks.
    pub(super) track_artist: Vec<String>,
    /// The terms of its labels' and companies' names.
    pub(super) label: Vec<String>,
    pub(super) barcodes: Vec<String>,
    pub(super) catalog_numbers: Vec<String>,
}

fn each_once(mut values: Vec<String>) -> Vec<String> {
    values.sort_unstable();
    values.dedup();
    values
}

/// The words of each artist's name and of the name the release prints.
fn names(artists: &[Element], out: &mut Vec<String>) {
    for artist in artists {
        out.extend(text::words(&without_suffix(artist.text_of("name"))));
        out.extend(text::words(&without_suffix(artist.text_of("anv"))));
    }
}

fn track_names(tracks: &[Element], out: &mut Vec<String>) {
    for track in tracks {
        names(track.list("artists"), out);
        track_names(track.list("sub_tracks"), out);
    }
}

/// A value a search names exactly, unless the release states none.
fn exact(value: String) -> Option<String> {
    (!value.is_empty() && value != "none").then_some(value)
}

pub(super) fn words(release: &Element) -> Words {
    let mut artist = Vec::new();
    names(release.list("artists"), &mut artist);
    let mut track_artist = Vec::new();
    track_names(release.list("tracklist"), &mut track_artist);
    let labels = release.list("labels").iter().map(|label| label.attribute("name"));
    let companies = release.list("companies").iter().map(|company| company.text_of("name"));
    Words {
        title: text::words(release.text_of("title")),
        artist: each_once(artist),
        track_artist: each_once(track_artist),
        label: each_once(
            labels
                .chain(companies)
                .flat_map(|name| text::label_terms(&without_suffix(name)))
                .collect(),
        ),
        barcodes: each_once(
            release
                .list("identifiers")
                .iter()
                .filter(|identifier| identifier.attribute("type") == "Barcode")
                .filter_map(|identifier| exact(text::barcode(identifier.attribute("value"))))
                .collect(),
        ),
        catalog_numbers: each_once(
            release
                .list("labels")
                .iter()
                .filter_map(|label| exact(text::catalog_number(label.attribute("catno"))))
                .collect(),
        ),
    }
}
