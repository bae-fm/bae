use super::*;

#[test]
fn a_member_that_must_not_be_there_is_found_across_reads() {
    // The reader hands over a few bytes at a time, so the name is in no one
    // read.
    let document = br#"{"id":"a","cover-art-archive":{"front":true}}"#;
    let (first, rest) = document.split_at(14);
    let found = forbidden_in(first.chain(rest));
    assert!(matches!(found, Err(BuildError::Forbidden(member)) if member.contains("cover-art")));
}

#[test]
fn a_string_that_quotes_a_member_is_not_the_member() {
    let document = br#"{"title":"\"annotation\": a title"}"#;
    assert!(forbidden_in(&document[..]).is_ok());
}
