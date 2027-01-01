//! The phone's key for bae's relay, which the app keeps in the phone's hardware
//! and uses when core asks.

use bae_own_computer::{AttestError, AttestedKey, SignError};

use super::*;

/// What a phone's app does with the phone's key for bae's relay, which it keeps in
/// the phone's hardware and hands the host at launch. The key proves to the relay
/// that a phone with bae on it vouches for a computer. Core calls one method at a
/// time, and takes a call that gives no answer in 2 minutes as no answer.
///
/// A key's id is the SHA-256 of its public point in uncompressed form, 65 bytes
/// that begin with 4. App Attest gives the same 32 bytes in Base64.
///
/// Core gives both calls the bytes to attest or sign as they are, and the app hashes
/// them where the system doesn't:
///
/// - An iPhone gives App Attest the SHA-256 of the bytes as `clientDataHash`, to
///   attest a key and to sign.
/// - An Android phone takes the SHA-256 of the bytes as the attestation challenge,
///   and signs the bytes themselves with ECDSA with SHA-256 (`SHA256withECDSA`),
///   which hashes them.
#[uniffi::export(callback_interface)]
#[async_trait::async_trait]
pub trait BridgePhoneAttester: Send + Sync {
    /// Attest a key over `bytes`. `made` is the id of a key that the app made in an
    /// earlier call and that has no attestation yet: an iPhone attests that one,
    /// and makes one where there is none. App Attest attests a key once, so an iPhone
    /// answers [`BridgeAttestError::KeyGone`] for a `made` that it attested before,
    /// whose attestation core didn't get to keep. Android fixes the challenge as it makes a
    /// key, so an Android phone makes another key at each call.
    async fn attest(
        &self,
        made: Option<Vec<u8>>,
        bytes: Vec<u8>,
    ) -> Result<BridgeAttestedKey, BridgeAttestError>;

    /// Sign `bytes` with the attested key whose id is `key`. An iPhone returns App
    /// Attest's assertion object, and an Android phone the signature in DER.
    async fn sign(&self, key: Vec<u8>, bytes: Vec<u8>) -> Result<Vec<u8>, BridgeSignError>;
}

/// A key and the proof that the phone's hardware made it.
#[derive(Debug, Clone, uniffi::Record)]
pub struct BridgeAttestedKey {
    /// The key's id.
    pub key: Vec<u8>,
    /// App Attest's attestation object, or the Android key's chain of
    /// certificates, from its own to Google's root, each in DER after its length as
    /// two bytes, the high one first.
    pub attestation: Vec<u8>,
}

/// Why the app attested no key.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum BridgeAttestError {
    /// The phone or its maker's service doesn't answer now, and a later call may
    /// work. `made` is the id of the key that waits for its attestation, where the
    /// app made one: the next call has it.
    #[error("no answer to attesting a key: {detail}")]
    NoAnswer { made: Option<Vec<u8>>, detail: String },
    /// The phone can't attest the key `made`: it no longer has the key, or App
    /// Attest attested it before, which it says as an invalid key. Core calls again
    /// at once for another key.
    #[error("the phone can't attest the key that it made before")]
    KeyGone,
    /// This phone can't attest a key, such as one whose system has no App Attest.
    /// Core asks again at the next launch.
    #[error("this phone can't attest a key")]
    CannotAttest,
}

/// Why the app signed nothing.
#[derive(Debug, thiserror::Error, uniffi::Error)]
pub enum BridgeSignError {
    /// The phone doesn't answer now, and a later call may work.
    #[error("no answer to signing: {detail}")]
    NoAnswer { detail: String },
    /// The phone no longer has the key. Core has the app attest another one.
    #[error("the phone has lost its key")]
    KeyGone,
}

/// Core's view of the app's attester. A throw that the app doesn't declare is
/// reported, and is no answer.
pub(super) struct PlatformAttester {
    attester: Box<dyn BridgePhoneAttester>,
    diagnostics: Diagnostics,
}

impl PlatformAttester {
    pub(super) fn new(attester: Box<dyn BridgePhoneAttester>, diagnostics: Diagnostics) -> Self {
        Self { attester, diagnostics }
    }

    /// The id that the app gave a key. Another length is a bug of the app's.
    fn id(&self, key: Vec<u8>) -> Result<coven::PhoneId, WrongKeyId> {
        key.try_into().map(coven::PhoneId).map_err(|key: Vec<u8>| {
            let wrong = WrongKeyId { length: key.len() };
            let operation = "name this phone's key for the relay";
            self.diagnostics.report_bug(operation, &bae_diagnostics::LocalDetail(&wrong));
            wrong
        })
    }
}

#[derive(Debug, thiserror::Error)]
#[error("the app named a key with {length} bytes, and an id has 32")]
struct WrongKeyId {
    length: usize,
}

#[async_trait::async_trait]
impl bae_own_computer::PhoneAttester for PlatformAttester {
    fn platform(&self) -> coven::PhonePlatform {
        match cfg!(target_os = "ios") {
            true => coven::PhonePlatform::Apple,
            false => coven::PhonePlatform::Android,
        }
    }

    async fn attest(
        &self,
        made: Option<coven::PhoneId>,
        bytes: Vec<u8>,
    ) -> Result<AttestedKey, AttestError> {
        let no_answer = |source| AttestError::NoAnswer { made, source };
        let answer = bae_bridge_shared::host_calls::host_call_async(
            |bug| self.diagnostics.panicked(bug),
            "attest this phone's key for the relay",
            self.attester.attest(made.map(|key| key.0.to_vec()), bytes),
        )
        .await
        .map_err(|failed| no_answer(Box::new(failed)))?;
        match answer {
            Ok(BridgeAttestedKey { key, attestation }) => {
                let key = self.id(key).map_err(|wrong| no_answer(Box::new(wrong)))?;
                Ok(AttestedKey { key, attestation })
            }
            Err(BridgeAttestError::NoAnswer { made: now, detail }) => {
                let now = now.map(|key| self.id(key)).transpose();
                let now = now.map_err(|wrong| no_answer(Box::new(wrong)))?;
                Err(AttestError::NoAnswer { made: now, source: detail.into() })
            }
            Err(BridgeAttestError::KeyGone) => Err(AttestError::KeyGone),
            Err(BridgeAttestError::CannotAttest) => Err(AttestError::CannotAttest),
        }
    }

    async fn sign(&self, key: coven::PhoneId, bytes: Vec<u8>) -> Result<Vec<u8>, SignError> {
        bae_bridge_shared::host_calls::host_call_async(
            |bug| self.diagnostics.panicked(bug),
            "sign with this phone's key for the relay",
            self.attester.sign(key.0.to_vec(), bytes),
        )
        .await
        .map_err(|failed| SignError::NoAnswer(Box::new(failed)))?
        .map_err(|error| match error {
            BridgeSignError::NoAnswer { detail } => SignError::NoAnswer(detail.into()),
            BridgeSignError::KeyGone => SignError::KeyGone,
        })
    }
}

#[cfg(all(feature = "oauth-providers", not(desktop)))]
#[uniffi::export]
impl BridgeHost {
    /// Have this phone vouch at bae's relay for the computers that keep its
    /// libraries, with the key that `attester` uses. The app calls it at launch,
    /// before the host opens, adds or resets a library. `app_version` is the
    /// version of bae: the relay is asked again about a phone that it refused once
    /// this is another one.
    pub fn set_phone_attester(&self, app_version: String, attester: Box<dyn BridgePhoneAttester>) {
        let attester = PlatformAttester::new(attester, self.diagnostics.clone());
        let runtime =
            self.runtime.as_ref().expect("a host that is still referenced holds its runtime");
        *self.phone_key.lock().expect(HOST_LOCK) = Some(Arc::new(bae_own_computer::PhoneKey::new(
            self.coven.clone(),
            Arc::new(attester),
            app_version,
            self.clock.clone(),
            runtime.handle().clone(),
            self.diagnostics.clone(),
        )));
    }
}

#[cfg(test)]
#[path = "phone_attester_tests.rs"]
mod tests;
