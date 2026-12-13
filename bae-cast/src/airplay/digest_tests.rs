use super::*;

#[test]
fn a_challenge_reads_its_realm_and_nonce() {
    let challenge =
        DigestChallenge::from_header(r#"Digest realm="airplay", nonce="9a4b3c""#).unwrap();
    assert_eq!(challenge, DigestChallenge { realm: "airplay".into(), nonce: "9a4b3c".into() });
}

#[test]
fn a_challenge_without_a_nonce_or_of_another_scheme_is_not_digest() {
    assert_eq!(DigestChallenge::from_header(r#"Digest realm="airplay""#), None);
    assert_eq!(DigestChallenge::from_header(r#"Basic realm="airplay""#), None);
}

#[test]
fn a_challenge_preserves_quoted_punctuation() {
    let challenge = DigestChallenge::from_header(
        r#"Digest realm="Living Room, West", nonce="abc=123", algorithm=MD5"#,
    )
    .unwrap();
    assert_eq!(
        challenge,
        DigestChallenge { realm: "Living Room, West".into(), nonce: "abc=123".into() }
    );
}

#[test]
fn a_challenge_reads_and_answers_escaped_quotes_and_backslashes() {
    let challenge =
        DigestChallenge::from_header(r#"digest Realm="Living \"Room\"", NONCE="abc\\123""#)
            .unwrap();
    assert_eq!(
        challenge,
        DigestChallenge { realm: "Living \"Room\"".into(), nonce: r"abc\123".into() }
    );
    let answer = challenge.authorization(DigestStyle::Standard, "hunter2", "OPTIONS", "*");
    assert!(
        answer.starts_with(r#"Digest username="", realm="Living \"Room\"", nonce="abc\\123","#),
        "{answer}"
    );
}

#[test]
fn a_challenge_rejects_a_parameter_without_an_equals_sign() {
    let header = r#"Digest realm="airplay", nonce="abc", extension, algorithm=MD5"#;
    assert_eq!(DigestChallenge::from_header(header), None);
}

#[test]
fn a_challenge_rejects_an_unclosed_quoted_value() {
    let header = r#"Digest realm="airplay", nonce="abc"#;
    assert_eq!(DigestChallenge::from_header(header), None);
}

#[test]
fn a_challenge_rejects_parameters_without_a_comma() {
    let header = r#"Digest realm="airplay" nonce="abc", nonce="def""#;
    assert_eq!(DigestChallenge::from_header(header), None);
}

#[test]
fn a_challenge_rejects_a_missing_value() {
    let header = r#"Digest realm="airplay", nonce="abc", extension="#;
    assert_eq!(DigestChallenge::from_header(header), None);
}

#[test]
fn a_challenge_rejects_a_duplicate_parameter() {
    let header = r#"Digest realm="airplay", nonce="abc", nonce="def""#;
    assert_eq!(DigestChallenge::from_header(header), None);
}

#[test]
fn a_challenge_followed_by_another_scheme_keeps_its_own_parameters() {
    let header = r#"Digest realm="airplay", nonce="abc", Basic realm="other""#;
    assert_eq!(
        DigestChallenge::from_header(header),
        Some(DigestChallenge { realm: "airplay".into(), nonce: "abc".into() })
    );
}

#[test]
fn a_challenge_followed_by_a_bare_scheme_keeps_its_own_parameters() {
    let header = r#"Digest realm="airplay", nonce="abc", Negotiate"#;
    assert_eq!(
        DigestChallenge::from_header(header),
        Some(DigestChallenge { realm: "airplay".into(), nonce: "abc".into() })
    );
}

#[test]
fn a_challenge_followed_by_a_scheme_with_token_credentials_is_readable() {
    let header = r#"Digest realm="airplay", nonce="abc", Negotiate YWJjZA=="#;
    assert!(DigestChallenge::from_header(header).is_some());
}

#[test]
fn a_challenge_rejects_malformed_trailing_credentials() {
    let header = r#"Digest realm="airplay", nonce="abc", nonce abc:def"#;
    assert_eq!(DigestChallenge::from_header(header), None);
}

#[test]
fn a_challenge_ignores_empty_header_list_entries() {
    let header = r#", , Digest realm="airplay", , nonce="abc", , Negotiate, ,"#;
    assert_eq!(
        DigestChallenge::from_header(header),
        Some(DigestChallenge { realm: "airplay".into(), nonce: "abc".into() })
    );
}

/// The answer is RFC 2617's response without `qop` and with an empty
/// username. The expected response is a fixed value, its MD5s computed apart
/// from this code (Python's hashlib):
/// `MD5(MD5(":airplay:hunter2") ":9a4b3c:" MD5("SETUP:rtsp://10.0.0.5/1"))`.
#[test]
fn the_answer_hashes_the_password_with_an_empty_username() {
    let challenge = DigestChallenge { realm: "airplay".into(), nonce: "9a4b3c".into() };
    assert_eq!(
        challenge.authorization(DigestStyle::Standard, "hunter2", "SETUP", "rtsp://10.0.0.5/1"),
        r#"Digest username="", realm="airplay", nonce="9a4b3c", uri="rtsp://10.0.0.5/1", response="61b3736a0f06beac20506e1cc717d4dc""#
    );
}

/// A first-generation AirPort Express wants the username `iTunes` and capital
/// hex, in the inner hashes too, which are hashed as text. The expected
/// response is a fixed value computed apart from this code (Python's hashlib,
/// each MD5 in capitals): `MD5(MD5("iTunes:raop:hunter2") ":9a4b3c:"
/// MD5("OPTIONS:*"))`.
#[test]
fn an_airport_express_answer_has_the_username_itunes_and_capital_hex() {
    let challenge = DigestChallenge { realm: "raop".into(), nonce: "9a4b3c".into() };
    assert_eq!(
        challenge.authorization(DigestStyle::AirPortExpress, "hunter2", "OPTIONS", "*"),
        r#"Digest username="iTunes", realm="raop", nonce="9a4b3c", uri="*", response="67C4333A674254D2423BEA888CA7555C""#
    );
}

/// The same challenge answered the standard way, for an OPTIONS request.
#[test]
fn a_standard_answer_to_options_uses_the_uri_star() {
    let challenge = DigestChallenge { realm: "raop".into(), nonce: "9a4b3c".into() };
    assert_eq!(
        challenge.authorization(DigestStyle::Standard, "hunter2", "OPTIONS", "*"),
        r#"Digest username="", realm="raop", nonce="9a4b3c", uri="*", response="ff8da56431d8938488e6d7dc55c21c66""#
    );
}
