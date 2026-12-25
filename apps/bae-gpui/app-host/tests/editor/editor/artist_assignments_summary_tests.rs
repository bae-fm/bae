//! How a closed artist field summarizes its artists: the names, and the badge core's read gives
//! the whole field.

use bae_gpui_bae_kit::{
    BridgeArtistField, BridgeCredited, BridgeOtherName, BridgePeopleStanding,
    BridgePersonAssignment, BridgePersonStanding, BridgeStandingCredit,
};
use bae_gpui_release_editing::ArtistAssignmentsSummary;

use super::people_fixtures::{person, typed};
use crate::test_strings::strings_in;

fn library(credited: BridgeCredited) -> BridgeStandingCredit {
    let standing = BridgePersonStanding::Library { image: None };
    BridgeStandingCredit { credited, standing }
}

fn new(name: &str) -> BridgeStandingCredit {
    let standing = BridgePersonStanding::New { suggested: None };
    BridgeStandingCredit { credited: typed(name), standing }
}

fn summary(
    standing: BridgePeopleStanding,
    credits: Vec<BridgeStandingCredit>,
) -> ArtistAssignmentsSummary {
    let field = BridgeArtistField { standing, credits };
    ArtistAssignmentsSummary::new(Some(&field), &strings_in("en-US"))
        .expect("a field that names artists has a summary")
}

#[test]
fn one_library_artist_summary() {
    let artist =
        BridgePersonAssignment::Picked { artist: person("Artist Name"), credit_name: None };
    let credit = library(BridgeCredited { artist, join: None });

    let summary = summary(BridgePeopleStanding::Library, vec![credit]);

    assert_eq!(summary.names, "Artist Name");
    assert_eq!(summary.badge, None);
}

#[test]
fn one_new_artist_summary() {
    let summary = summary(BridgePeopleStanding::New, vec![new("New Artist Name")]);

    assert_eq!(summary.names, "New Artist Name");
    assert_eq!(summary.badge.as_deref(), Some("New"));
}

#[test]
fn several_artists_summary() {
    let mut first = new("First Artist");
    first.standing = BridgePersonStanding::Library { image: None };
    let credits = vec![first, new("Second Artist"), new("Third Artist")];

    let summary = summary(BridgePeopleStanding::SomeNew { count: 2 }, credits);

    assert_eq!(summary.names, "First Artist, Second Artist, and Third Artist");
    assert_eq!(summary.badge.as_deref(), Some("2 new"));
}

#[test]
fn credit_line_summary() {
    let credit_name = BridgeOtherName { key: "first alias".into(), name: "First Alias".into() };
    let artist = BridgePersonAssignment::Picked {
        artist: person("First Artist"),
        credit_name: Some(credit_name),
    };
    let first = library(BridgeCredited { artist, join: Some(" feat. ".into()) });

    let summary =
        summary(BridgePeopleStanding::SomeNew { count: 1 }, vec![first, new("Second Artist")]);

    assert_eq!(summary.names, "First Alias feat. Second Artist");
}

#[test]
fn empty_field_has_no_summary() {
    assert_eq!(ArtistAssignmentsSummary::new(None, &strings_in("en-US")), None);
}

#[test]
fn a_field_that_names_no_artist_has_no_summary() {
    let field = BridgeArtistField { standing: BridgePeopleStanding::Library, credits: Vec::new() };
    assert_eq!(ArtistAssignmentsSummary::new(Some(&field), &strings_in("en-US")), None);
}
