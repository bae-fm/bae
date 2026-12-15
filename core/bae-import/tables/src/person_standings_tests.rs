use super::*;

/// A credit's JSON must say whether it suggests anyone: a credit without the
/// key is unreadable rather than read as no suggestions.
#[test]
fn a_credit_without_its_suggestions_key_is_unreadable() {
    let field = |credit: &str| {
        format!(
            r#"{{"kind":"new","count":null,"credits":[{{"credit":{{"kind":"credit","person_id":null,"name":"Artist Name","sort_name":null,"musicbrainz_artist_id":null,"discogs_artist_id":null,"credit_key":null,"credit_name":null,"credited_as":null,"join_phrase":null}},{credit}}}]}}"#
        )
    };
    assert!(artist_field_of_json(&field(r#""kind":"new","suggested":null"#)).is_ok());
    assert!(artist_field_of_json(&field(r#""kind":"new""#)).is_err());
}

/// A credit in the library names the artist it is in the library as: a library
/// credit with no artist is unreadable rather than a credit with no picture.
#[test]
fn a_library_credit_without_its_artist_is_unreadable() {
    let field = |credit: &str| {
        format!(
            r#"{{"kind":"library","count":null,"credits":[{{"credit":{{"kind":"credit","person_id":null,"name":"Artist Name","sort_name":null,"musicbrainz_artist_id":null,"discogs_artist_id":null,"credit_key":null,"credit_name":null,"credited_as":null,"join_phrase":null}},{credit}}}]}}"#
        )
    };
    assert!(artist_field_of_json(&field(
        r#""kind":"library","suggested":null,"library_person_id":"library-artist","image_version":null"#
    ))
    .is_ok());
    assert!(artist_field_of_json(&field(
        r#""kind":"library","suggested":null,"library_person_id":null,"image_version":null"#
    ))
    .is_err());
}
