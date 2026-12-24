use super::*;

fn credited(names: &[&str]) -> Vec<Credited> {
    Credited::plain_list(names.iter().map(|name| PersonAssignment::named(*name)))
}

fn place(at: u32, name: &str) -> CreditPlace {
    CreditPlace { at, artist: PersonAssignment::named(name) }
}

#[test]
fn a_removal_takes_the_credit_at_its_place() {
    let mut credits = credited(&["A", "B", "A"]);

    CreditsEdit::Remove(place(2, "A")).apply(&mut credits);

    assert_eq!(credits, credited(&["A", "B"]));
}

#[test]
fn a_moved_credit_is_found_by_its_artist_and_a_gone_one_is_left_out() {
    let mut credits = credited(&["B"]);

    CreditsEdit::Remove(place(1, "B")).apply(&mut credits);
    CreditsEdit::Remove(place(0, "A")).apply(&mut credits);

    assert_eq!(credits, credited(&[]));
}

#[test]
fn a_replacement_keeps_the_join_and_credits_the_artist_even_once_the_credit_is_gone() {
    let artist = ExistingPerson {
        person_id: "person".to_string(),
        name: "Picked".to_string(),
        sort_name: None,
        musicbrainz_artist_id: None,
        discogs_artist_id: None,
    };
    let picked = PersonAssignment::picked(artist.clone());
    let mut credits = credited(&["A", "B"]);
    credits[0].join = Some(" & ".to_string());

    CreditsEdit::Replace { credit: place(0, "A"), artist: artist.clone() }.apply(&mut credits);
    assert_eq!(credits[0].artist, picked);
    assert_eq!(credits[0].join.as_deref(), Some(" & "));

    CreditsEdit::Replace { credit: place(0, "Gone"), artist }.apply(&mut credits);
    assert_eq!(credits.len(), 3);
    assert_eq!(credits[2].artist, picked);
}

#[test]
fn a_typed_credit_is_found_by_its_name_whatever_else_it_states() {
    let mut credits = credited(&["A"]);
    let seen = PersonAssignment::Credit {
        credit: bae_catalogs::credits::ArtistCredit {
            sort_name: Some("A, The".to_string()),
            ..bae_catalogs::credits::ArtistCredit::named("A")
        },
    };

    CreditsEdit::Remove(CreditPlace { at: 0, artist: seen }).apply(&mut credits);

    assert_eq!(credits, credited(&[]));
}

#[test]
fn a_removal_of_a_credit_the_field_lacks_is_logged() {
    let mut credits = credited(&["B"]);

    let logs = bae_util::test_logs::capture_warn_logs(|| {
        CreditsEdit::Remove(place(0, "Gone")).apply(&mut credits);
    });

    assert!(logs.contains("Gone"), "{logs}");
}

#[test]
fn a_replacement_of_a_credit_the_field_lacks_is_logged() {
    let mut credits = credited(&["B"]);
    let artist = ExistingPerson {
        person_id: "person".to_string(),
        name: "Picked".to_string(),
        sort_name: None,
        musicbrainz_artist_id: None,
        discogs_artist_id: None,
    };

    let logs = bae_util::test_logs::capture_warn_logs(|| {
        CreditsEdit::Replace { credit: place(0, "Gone"), artist }.apply(&mut credits);
    });

    assert!(logs.contains("Gone"), "{logs}");
}
