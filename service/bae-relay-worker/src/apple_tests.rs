//! Checks of a statement that a real iPhone made (tests/data/README.md).

use super::{check_request, enroll, Environment, Expected};
use crate::certificate::Certificate;
use crate::Fault;
use rsa::sha2::{Digest, Sha256};

const ATTESTATION: &[u8] = include_bytes!("../tests/data/apple-attestation.cbor");
const ASSERTION: &[u8] = include_bytes!("../tests/data/apple-assertion.cbor");
const ROOT: &str = include_str!("../tests/data/apple-root.pem");
const APP: &str = "6MURL8TA57.de.vincent-haupert.apple-appattest-poc";
/// What the app had its key attested for, and what the key signed later.
const SIGNED: &[u8] = b"wurzelpfropf";
const PHONE: &str = "6266c93b8c799c41d4be7729f73756b9566334110c8099f771d493a005d07b73";
/// When the phone asked, on 23 January 2021.
const THEN: u64 = 1_611_404_013;

fn phone() -> Vec<u8> {
    hex::decode(PHONE).unwrap()
}

fn enrolled(environment: Environment, app: &str, now: u64) -> Result<Vec<u8>, Fault> {
    let root = Certificate::from_pem(ROOT).unwrap();
    let statement = Sha256::digest(SIGNED).into();
    let expected = Expected { app, environment, root: &root, statement, phone: &phone(), now };
    enroll(ATTESTATION, &expected)
}

#[test]
fn an_iphones_statement_enrolls_its_key_which_then_signs() {
    let key = enrolled(Environment::Development, APP, THEN).unwrap();

    assert_eq!(Sha256::digest(&key).as_slice(), phone());
    assert_eq!(check_request(ASSERTION, &key, APP, SIGNED).unwrap(), 1);
}

#[test]
fn a_development_builds_statement_is_refused() {
    let refused = enrolled(Environment::Production, APP, THEN);

    assert!(matches!(refused, Err(Fault::DevelopmentApp)), "{refused:?}");
}

#[test]
fn another_apps_statement_is_refused() {
    let refused = enrolled(Environment::Development, "6MURL8TA57.fm.bae.bae", THEN);

    assert!(matches!(refused, Err(Fault::OtherApp)), "{refused:?}");
}

#[test]
fn a_statement_is_refused_after_its_certificates_end() {
    let refused = enrolled(Environment::Development, APP, THEN + 7 * 86_400);

    assert!(matches!(refused, Err(Fault::Attestation(_))), "{refused:?}");
}

#[test]
fn a_signature_over_other_bytes_is_refused() {
    let key = enrolled(Environment::Development, APP, THEN).unwrap();

    let refused = check_request(ASSERTION, &key, APP, b"other bytes");

    assert!(matches!(refused, Err(Fault::Signature(_))), "{refused:?}");
}
