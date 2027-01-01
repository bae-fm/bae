//! The app's attester as core calls it.

use std::sync::Mutex;

use bae_own_computer::PhoneAttester;

use super::*;

/// An app that gives one answer to each call.
struct App {
    attests: Mutex<Option<Result<BridgeAttestedKey, BridgeAttestError>>>,
}

#[async_trait::async_trait]
impl BridgePhoneAttester for App {
    async fn attest(
        &self,
        made: Option<Vec<u8>>,
        _bytes: Vec<u8>,
    ) -> Result<BridgeAttestedKey, BridgeAttestError> {
        assert_eq!(made, Some(MADE.0.to_vec()));
        self.attests.lock().unwrap().take().expect("the app throws what it doesn't declare")
    }

    async fn sign(&self, key: Vec<u8>, _bytes: Vec<u8>) -> Result<Vec<u8>, BridgeSignError> {
        Ok(key)
    }
}

const MADE: coven::PhoneId = coven::PhoneId([1; 32]);

/// What core hears when the app answers `answer` about the key [`MADE`]. None is a
/// throw.
async fn heard(
    answer: Option<Result<BridgeAttestedKey, BridgeAttestError>>,
) -> Result<AttestedKey, AttestError> {
    let app = App { attests: Mutex::new(answer) };
    let attester = PlatformAttester::new(Box::new(app), Diagnostics::noop());
    attester.attest(Some(MADE), vec![9]).await
}

fn attested(key: Vec<u8>) -> Option<Result<BridgeAttestedKey, BridgeAttestError>> {
    Some(Ok(BridgeAttestedKey { key, attestation: vec![7] }))
}

#[tokio::test]
async fn an_attested_key_reaches_core() {
    let expected = AttestedKey { key: coven::PhoneId([2; 32]), attestation: vec![7] };
    assert_eq!(heard(attested(vec![2; 32])).await.unwrap(), expected);
}

#[tokio::test]
async fn the_apps_refusals_reach_core() {
    let no_answer = BridgeAttestError::NoAnswer { made: Some(vec![3; 32]), detail: "away".into() };
    assert!(matches!(
        heard(Some(Err(no_answer))).await,
        Err(AttestError::NoAnswer { made: Some(coven::PhoneId(key)), .. }) if key == [3; 32]
    ));
    let gone = heard(Some(Err(BridgeAttestError::KeyGone))).await;
    assert!(matches!(gone, Err(AttestError::KeyGone)));
    let cannot = heard(Some(Err(BridgeAttestError::CannotAttest))).await;
    assert!(matches!(cannot, Err(AttestError::CannotAttest)));
}

/// A bug of the app's. The phone asks again later about the key it had.
#[tokio::test]
async fn a_key_id_of_another_length_is_no_answer() {
    let heard = heard(attested(vec![2; 31])).await;
    assert!(matches!(heard, Err(AttestError::NoAnswer { made: Some(MADE), .. })));
}

/// A bug of the app's. The phone asks again later about the key it had.
#[tokio::test]
async fn an_undeclared_throw_is_no_answer() {
    let heard = heard(None).await;
    assert!(matches!(heard, Err(AttestError::NoAnswer { made: Some(MADE), .. })));
}

#[tokio::test]
async fn the_app_signs_with_the_key_that_core_names() {
    let app = App { attests: Mutex::new(None) };
    let attester = PlatformAttester::new(Box::new(app), Diagnostics::noop());
    assert_eq!(attester.sign(MADE, vec![9]).await.unwrap(), MADE.0);
}
