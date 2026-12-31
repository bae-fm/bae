//! Apple's App Attest: a statement that an iPhone's Secure Enclave made a key
//! for one app, and what that key signs later.
//! <https://developer.apple.com/documentation/devicecheck/validating-apps-that-connect-to-your-server>

use crate::certificate::{check_apple, tagged, values, Certificate};
use crate::Fault;
use ciborium::Value;
use der::asn1::{AnyRef, ObjectIdentifier};
use der::Decode;
use p256::ecdsa::signature::Verifier;
use rsa::sha2::{Digest, Sha256};

/// bae's id at Apple, after the team's.
const BUNDLE: &str = "fm.bae.bae";
/// The extension with the value that the statement was made for.
const NONCE: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113635.100.8.2");

/// Where the app that asks was built for: one that a person installs, or one
/// that a developer runs.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum Environment {
    Production,
    #[cfg(test)]
    Development,
}

const PRODUCTION: &[u8; 16] = b"appattest\0\0\0\0\0\0\0";
const DEVELOPMENT: &[u8; 16] = b"appattestdevelop";

/// The app that Apple's statements have to name: `<team>.<bundle>`.
pub(crate) fn app(team: &str) -> String {
    format!("{team}.{BUNDLE}")
}

/// What an enrollment's statement is checked against.
pub(crate) struct Expected<'a> {
    pub(crate) app: &'a str,
    pub(crate) environment: Environment,
    pub(crate) root: &'a Certificate,
    /// The SHA-256 of the bytes the statement is for.
    pub(crate) statement: [u8; 32],
    /// The id the phone gives its key: the SHA-256 of its point.
    pub(crate) phone: &'a [u8],
    pub(crate) now: u64,
}

/// Check the attestation of a phone's new key, and give the key's point.
pub(crate) fn enroll(attestation: &[u8], expected: &Expected<'_>) -> Result<Vec<u8>, Fault> {
    let object = map(attestation)?;
    if entry(&object, "fmt")?.as_text() != Some("apple-appattest") {
        return Err(Fault::Attestation("the statement has another format"));
    }
    let statement = entry(&object, "attStmt")?.as_map();
    let statement = statement.ok_or(Fault::Attestation("the statement is no map"))?;
    let chain = entry(statement, "x5c")?.as_array();
    let chain = chain.ok_or(Fault::Attestation("the chain is no list"))?;
    let chain: Vec<Certificate> = chain
        .iter()
        .map(|certificate| Certificate::from_der(bytes(certificate)?))
        .collect::<Result<_, _>>()?;
    let leaf = chain.first().ok_or(Fault::Attestation("the chain is empty"))?;
    check_apple(&chain, expected.root, expected.now)?;

    let data = bytes(entry(&object, "authData")?)?;
    let made_for = Sha256::new().chain_update(data).chain_update(expected.statement).finalize();
    if nonce(leaf)? != made_for.as_slice() {
        return Err(Fault::Attestation("the statement is for another challenge"));
    }
    let key = leaf.p256_point()?;
    if Sha256::digest(&key).as_slice() != expected.phone {
        return Err(Fault::Attestation("the statement is for another key"));
    }

    let data = Authenticator::read(data)?;
    data.check_app(expected.app)?;
    let environment = match data.credential {
        Some(credential) if credential.id == expected.phone => credential.environment,
        _ => return Err(Fault::Attestation("the statement names another key")),
    };
    let wanted = match expected.environment {
        Environment::Production => PRODUCTION,
        #[cfg(test)]
        Environment::Development => DEVELOPMENT,
    };
    if environment != wanted {
        return Err(match environment == DEVELOPMENT {
            true => Fault::DevelopmentApp,
            false => Fault::Attestation("the statement is of an unknown environment"),
        });
    }
    if data.counter != 0 {
        return Err(Fault::Attestation("the key has signed before"));
    }
    Ok(key)
}

/// Check that the enrolled key with the point `key` signed `signed` in `app`,
/// and give the key's count of signatures.
pub(crate) fn check_request(
    assertion: &[u8],
    key: &[u8],
    app: &str,
    signed: &[u8],
) -> Result<u32, Fault> {
    let object = map(assertion)?;
    let data = bytes(entry(&object, "authenticatorData")?)?;
    let signature = bytes(entry(&object, "signature")?)?;
    let made_for = Sha256::new().chain_update(data).chain_update(Sha256::digest(signed)).finalize();
    p256::ecdsa::VerifyingKey::from_sec1_bytes(key)?
        .verify(&made_for, &p256::ecdsa::Signature::from_der(signature)?)?;
    let data = Authenticator::read(data)?;
    data.check_app(app)?;
    Ok(data.counter)
}

/// What the Secure Enclave states with each signature.
struct Authenticator<'a> {
    app: &'a [u8],
    counter: u32,
    /// The key a statement is about, which an attestation alone names.
    credential: Option<Credential<'a>>,
}

struct Credential<'a> {
    environment: &'a [u8; 16],
    id: &'a [u8],
}

impl<'a> Authenticator<'a> {
    fn read(data: &'a [u8]) -> Result<Self, Fault> {
        const SHORT: Fault = Fault::Attestation("the authenticator's data is too short");
        let (app, rest) = data.split_at_checked(32).ok_or(SHORT)?;
        let (_flags, rest) = rest.split_at_checked(1).ok_or(SHORT)?;
        let (counter, rest) = rest.split_first_chunk::<4>().ok_or(SHORT)?;
        let credential = match rest.split_first_chunk::<16>() {
            None => None,
            Some((environment, rest)) => {
                let (length, rest) = rest.split_first_chunk::<2>().ok_or(SHORT)?;
                let length = usize::from(u16::from_be_bytes(*length));
                let id = rest.get(..length).ok_or(SHORT)?;
                Some(Credential { environment, id })
            }
        };
        Ok(Self { app, counter: u32::from_be_bytes(*counter), credential })
    }

    fn check_app(&self, app: &str) -> Result<(), Fault> {
        match self.app == Sha256::digest(app.as_bytes()).as_slice() {
            true => Ok(()),
            false => Err(Fault::OtherApp),
        }
    }
}

/// The value that the leaf states the attestation was made for.
fn nonce(leaf: &Certificate) -> Result<&[u8], Fault> {
    let extension = leaf.extension(NONCE);
    let extension = extension.ok_or(Fault::Attestation("the certificate has no nonce"))?;
    let nonce = tagged(&values(AnyRef::from_der(extension)?)?, 1)?;
    Ok(nonce.ok_or(Fault::Attestation("the certificate has no nonce"))?.value())
}

fn map(cbor: &[u8]) -> Result<Vec<(Value, Value)>, Fault> {
    match ciborium::from_reader(cbor)? {
        Value::Map(entries) => Ok(entries),
        _ => Err(Fault::Attestation("the statement is no map")),
    }
}

fn entry<'a>(map: &'a [(Value, Value)], name: &str) -> Result<&'a Value, Fault> {
    let found = map.iter().find(|(key, _)| key.as_text() == Some(name));
    found.map(|(_, value)| value).ok_or(Fault::Attestation("the statement lacks an entry"))
}

fn bytes(value: &Value) -> Result<&[u8], Fault> {
    let bytes = value.as_bytes().map(Vec::as_slice);
    bytes.ok_or(Fault::Attestation("an entry of the statement has no bytes"))
}

#[cfg(test)]
#[path = "apple_tests.rs"]
mod tests;
