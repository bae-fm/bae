//! The answers, as Discogs writes them in JSON, with the fields bae reads. A
//! release and a master have no images.

use super::xml::Element;
use crate::BuildError;
use bae_types::discogs_name::without_suffix;
use serde::Serialize;

#[derive(Serialize)]
struct Artist<'a> {
    id: u32,
    name: &'a str,
    #[serde(skip_serializing_if = "str::is_empty")]
    anv: &'a str,
    #[serde(skip_serializing_if = "str::is_empty")]
    join: &'a str,
    #[serde(skip_serializing_if = "str::is_empty")]
    role: &'a str,
    #[serde(skip_serializing_if = "str::is_empty")]
    tracks: &'a str,
}

#[derive(Serialize)]
struct Label<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    id: Option<u32>,
    name: &'a str,
    catno: &'a str,
}

#[derive(Serialize)]
struct Format<'a> {
    name: &'a str,
    qty: &'a str,
    #[serde(skip_serializing_if = "str::is_empty")]
    text: &'a str,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    descriptions: Vec<&'a str>,
}

#[derive(Serialize)]
struct Identifier<'a> {
    r#type: &'a str,
    #[serde(skip_serializing_if = "str::is_empty")]
    value: &'a str,
}

#[derive(Serialize)]
struct Company<'a> {
    name: &'a str,
}

#[derive(Serialize)]
struct Track<'a> {
    position: &'a str,
    type_: &'static str,
    title: &'a str,
    #[serde(skip_serializing_if = "str::is_empty")]
    duration: &'a str,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    artists: Vec<Artist<'a>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    extraartists: Vec<Artist<'a>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    sub_tracks: Vec<Track<'a>>,
}

#[derive(Serialize)]
struct ReleaseAnswer<'a> {
    id: u32,
    title: &'a str,
    year: u32,
    #[serde(skip_serializing_if = "str::is_empty")]
    country: &'a str,
    #[serde(skip_serializing_if = "str::is_empty")]
    notes: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    master_id: Option<u32>,
    artists: Vec<Artist<'a>>,
    labels: Vec<Label<'a>>,
    extraartists: Vec<Artist<'a>>,
    formats: Vec<Format<'a>>,
    identifiers: Vec<Identifier<'a>>,
    companies: Vec<Company<'a>>,
    tracklist: Vec<Track<'a>>,
}

#[derive(Serialize)]
struct MasterAnswer<'a> {
    id: u32,
    title: &'a str,
    year: u32,
    #[serde(skip_serializing_if = "Option::is_none")]
    main_release: Option<u32>,
    artists: Vec<Artist<'a>>,
}

#[derive(Serialize)]
struct SearchEntry<'a> {
    id: u32,
    r#type: &'static str,
    title: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    year: Option<String>,
    #[serde(skip_serializing_if = "str::is_empty")]
    country: &'a str,
    #[serde(skip_serializing_if = "Option::is_none")]
    master_id: Option<u32>,
    formats: Vec<Format<'a>>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    label: Vec<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    catno: Option<&'a str>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    barcode: Vec<&'a str>,
}

fn json(answer: &impl Serialize) -> Result<Vec<u8>, BuildError> {
    serde_json::to_vec(answer).map_err(BuildError::Json)
}

/// A number the dump states, where one must be.
pub(super) fn number(text: &str, what: &str) -> Result<u32, BuildError> {
    text.trim()
        .parse()
        .map_err(|error| BuildError::Malformed(format!("{what} {text:?} is no number: {error}")))
}

/// A number the dump may leave out, or state as 0 for none.
pub(super) fn stated(text: &str, what: &str) -> Result<Option<u32>, BuildError> {
    match text.trim() {
        "" => Ok(None),
        text => Ok(Some(number(text, what)?).filter(|number| *number != 0)),
    }
}

fn artists(elements: &[Element]) -> Result<Vec<Artist<'_>>, BuildError> {
    elements
        .iter()
        .map(|artist| {
            Ok(Artist {
                // A credit with no artist page, which the dump gives no id
                // and Discogs answers as 0.
                id: stated(artist.text_of("id"), "an artist's id")?.unwrap_or(0),
                name: artist.text_of("name"),
                anv: artist.text_of("anv"),
                join: artist.text_of("join"),
                role: artist.text_of("role"),
                tracks: artist.text_of("tracks"),
            })
        })
        .collect()
}

fn formats(release: &Element) -> Vec<Format<'_>> {
    release
        .list("formats")
        .iter()
        .map(|format| Format {
            name: format.attribute("name"),
            qty: format.attribute("qty"),
            text: format.attribute("text"),
            descriptions: format.list("descriptions").iter().map(Element::text).collect(),
        })
        .collect()
}

/// The dump doesn't state a track's type, which Discogs's answers do: a track
/// with tracks in it is an index, and one with no position among tracks that
/// have positions is a heading.
fn tracks(elements: &[Element]) -> Result<Vec<Track<'_>>, BuildError> {
    let placed = elements.iter().any(|track| !track.text_of("position").is_empty());
    elements
        .iter()
        .map(|track| {
            let position = track.text_of("position");
            let sub_tracks = tracks(track.list("sub_tracks"))?;
            let kind = match (sub_tracks.is_empty(), placed && position.is_empty()) {
                (false, _) => "index",
                (true, true) => "heading",
                (true, false) => "track",
            };
            Ok(Track {
                position,
                type_: kind,
                title: track.text_of("title"),
                duration: track.text_of("duration"),
                artists: artists(track.list("artists"))?,
                extraartists: artists(track.list("extraartists"))?,
                sub_tracks,
            })
        })
        .collect()
}

/// The year of the date a release states, 0 where it states none, as Discogs
/// answers.
pub(super) fn year(release: &Element) -> Result<u32, BuildError> {
    match release.text_of("released").get(..4) {
        // Some dates are written as "?" or in words.
        Some(year) if year.bytes().all(|byte| byte.is_ascii_digit()) => {
            number(year, "a release's year")
        }
        Some(_) | None => Ok(0),
    }
}

/// The line that names the artists of an element's list.
pub(super) fn credit_line(artists_of: &[Element]) -> Result<String, BuildError> {
    Ok(line_of(&artists(artists_of)?))
}

/// The line a search result's title names the artists on.
fn line_of(artists: &[Artist<'_>]) -> String {
    let mut line = String::new();
    for (position, artist) in artists.iter().enumerate() {
        let name = match artist.anv.is_empty() {
            true => artist.name,
            false => artist.anv,
        };
        line.push_str(&without_suffix(name));
        if position + 1 < artists.len() {
            match artist.join.trim() {
                "" | "," => line.push_str(", "),
                join => {
                    line.push(' ');
                    line.push_str(join);
                    line.push(' ');
                }
            }
        }
    }
    line
}

/// A release's document and what a search shows of it.
pub(super) struct Release {
    pub(super) id: u32,
    /// Its master, or 0 for a release with none.
    pub(super) master: u32,
    pub(super) answer: Vec<u8>,
    pub(super) entry: Vec<u8>,
}

pub(super) fn release(element: &Element) -> Result<Release, BuildError> {
    let id = number(element.attribute("id"), "a release's id")?;
    let master = stated(element.text_of("master_id"), "a master's id")?;
    let title = element.text_of("title");
    let country = element.text_of("country");
    let year = year(element)?;
    let artists_of_release = artists(element.list("artists"))?;
    let labels = element
        .list("labels")
        .iter()
        .map(|label| {
            Ok(Label {
                id: stated(label.attribute("id"), "a label's id")?,
                name: label.attribute("name"),
                catno: label.attribute("catno"),
            })
        })
        .collect::<Result<Vec<_>, BuildError>>()?;
    let identifiers: Vec<Identifier<'_>> = element
        .list("identifiers")
        .iter()
        .map(|identifier| Identifier {
            r#type: identifier.attribute("type"),
            value: identifier.attribute("value"),
        })
        .collect();
    let companies: Vec<Company<'_>> = element
        .list("companies")
        .iter()
        .map(|company| Company { name: company.text_of("name") })
        .collect();

    let line = line_of(&artists_of_release);
    // Discogs names each label and company once, the labels first.
    let mut names: Vec<&str> = Vec::new();
    for name in labels.iter().map(|label| label.name).chain(companies.iter().map(|c| c.name)) {
        if !names.contains(&name) {
            names.push(name);
        }
    }
    let entry = json(&SearchEntry {
        id,
        r#type: "release",
        title: match line.is_empty() {
            true => title.to_string(),
            false => format!("{line} - {title}"),
        },
        year: (year != 0).then(|| year.to_string()),
        country,
        master_id: master,
        formats: formats(element),
        label: names,
        catno: labels.first().map(|label| label.catno),
        barcode: identifiers
            .iter()
            .filter(|identifier| identifier.r#type == "Barcode" && !identifier.value.is_empty())
            .map(|identifier| identifier.value)
            .collect(),
    })?;
    let answer = json(&ReleaseAnswer {
        id,
        title,
        year,
        country,
        notes: element.text_of("notes"),
        master_id: master,
        artists: artists_of_release,
        labels,
        extraartists: artists(element.list("extraartists"))?,
        formats: formats(element),
        identifiers,
        companies,
        tracklist: tracks(element.list("tracklist"))?,
    })?;
    Ok(Release { id, master: master.unwrap_or(0), answer, entry })
}

/// A master's id and document.
pub(super) fn master(element: &Element) -> Result<(u32, Vec<u8>), BuildError> {
    let id = number(element.attribute("id"), "a master's id")?;
    let answer = json(&MasterAnswer {
        id,
        title: element.text_of("title"),
        year: stated(element.text_of("year"), "a master's year")?.unwrap_or(0),
        main_release: stated(element.text_of("main_release"), "a main release")?,
        artists: artists(element.list("artists"))?,
    })?;
    Ok((id, answer))
}
