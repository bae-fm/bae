//! What bae's relay checks (spec/bae.md §12), as a WebAssembly module that its
//! Worker runs: that a computer or a phone signed what it sent, that a phone's
//! key is in the hardware of a real phone and belongs to bae's app, and what
//! Google publishes about its attestations.
//!
//! The Worker's JavaScript (worker/check.js) writes a [`Check`] as JSON where
//! [`bae_input`] says and calls [`bae_check`], whose output is an [`Answer`] as
//! JSON of the length that [`bae_output_length`] gives. The relay's own rules,
//! such as its limits and who vouches for whom, are in the JavaScript, which
//! has the connections and the database.

mod android;
mod apple;
mod certificate;
mod signed;

use certificate::Certificate;
use rsa::sha2::{Digest, Sha256};
use serde::{Deserialize, Serialize};
use std::cell::RefCell;
use std::collections::BTreeMap;

/// Why a check does not pass.
#[derive(Debug, thiserror::Error)]
enum Fault {
    /// A signature is not of the key, or not over the bytes.
    #[error("a signature does not verify: {0}")]
    Signature(#[from] p256::ecdsa::signature::Error),
    #[error("a certificate's signature does not verify: {0}")]
    Certificate(p256::ecdsa::signature::Error),
    #[error("the attestation does not hold: {0}")]
    Attestation(&'static str),
    #[error("the attestation is no DER: {0}")]
    Der(#[from] der::Error),
    #[error("the attestation is no CBOR: {0}")]
    Cbor(#[from] ciborium::de::Error<std::io::Error>),
    #[error("a certificate's RSA key is damaged: {0}")]
    RsaKey(#[from] rsa::pkcs8::spki::Error),
    #[error("a certificate's RSA signature does not verify: {0}")]
    Rsa(#[from] rsa::Error),
    #[error("the key belongs to another app, or to a build that somebody else signed")]
    OtherApp,
    #[error("the app is a development build")]
    DevelopmentApp,
    #[error("the phone is unlocked, or did not start its maker's system")]
    PhoneNotVerified,
    #[error("Google's list of certificates is no list: {0}")]
    List(#[from] serde_json::Error),
}

/// Bytes as hexadecimal text.
#[derive(Deserialize, Serialize)]
struct Hex(#[serde(with = "hex::serde")] Vec<u8>);

#[derive(Deserialize)]
#[serde(rename_all = "lowercase")]
enum Platform {
    Apple,
    Android,
}

#[derive(Deserialize)]
#[serde(tag = "check", rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Check {
    /// That a computer has the private key of its name.
    Computer { computer: Hex, relay: String, challenge: Hex, signature: Hex },
    /// That a computer agrees to a phone.
    Agreement { computer: Hex, relay: String, challenge: Hex, phone: Hex, signature: Hex },
    /// That a phone's new key may vouch.
    Enrollment {
        platform: Platform,
        phone: Hex,
        relay: String,
        challenge: Hex,
        attestation: Hex,
        /// Seconds since 1970.
        now: u64,
        apple_team: String,
        apple_root: String,
        android_signer: Hex,
        google_roots: Vec<Hex>,
    },
    /// That an enrolled phone made a request.
    Request {
        platform: Platform,
        key: Hex,
        relay: String,
        challenge: Hex,
        request: Hex,
        signature: Hex,
        apple_team: String,
    },
    /// What Google publishes: its roots and the certificates it revoked.
    Google { roots: String, status: String },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
enum Answer {
    Signed,
    Enrolled {
        key: Hex,
        /// An Android phone's certificates, which Google may revoke later.
        serials: Vec<String>,
    },
    Requested {
        /// How often an iPhone's key has signed.
        counter: Option<u32>,
    },
    Google {
        /// The keys of the roots.
        roots: Vec<Hex>,
        /// The serial numbers of the revoked certificates.
        revoked: Vec<String>,
    },
    Refused {
        reason: Reason,
        why: String,
    },
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
enum Reason {
    Signature,
    Attestation,
    OtherApp,
    DevelopmentApp,
    PhoneNotVerified,
}

/// Google's list of revoked certificates. An entry's status is REVOKED or
/// SUSPENDED, and the relay refuses both.
#[derive(Deserialize)]
struct Status {
    entries: BTreeMap<String, serde_json::Value>,
}

fn check(check: Check) -> Result<Answer, Fault> {
    match check {
        Check::Computer { computer, relay, challenge, signature } => {
            let signed = signed::bytes(signed::COMPUTER, &relay, &[&challenge.0]);
            check_computer(&computer.0, &signed, &signature.0)?;
            Ok(Answer::Signed)
        }
        Check::Agreement { computer, relay, challenge, phone, signature } => {
            let signed = signed::bytes(signed::AGREEMENT, &relay, &[&challenge.0, &phone.0]);
            check_computer(&computer.0, &signed, &signature.0)?;
            Ok(Answer::Signed)
        }
        Check::Enrollment {
            platform,
            phone,
            relay,
            challenge,
            attestation,
            now,
            apple_team,
            apple_root,
            android_signer,
            google_roots,
        } => {
            let signed = signed::bytes(signed::ENROLLMENT, &relay, &[&challenge.0]);
            let statement: [u8; 32] = Sha256::digest(signed).into();
            match platform {
                Platform::Apple => {
                    let expected = apple::Expected {
                        app: &apple::app(&apple_team),
                        environment: apple::Environment::Production,
                        root: &Certificate::from_pem(&apple_root)?,
                        statement,
                        phone: &phone.0,
                        now,
                    };
                    let key = apple::enroll(&attestation.0, &expected).map_err(of_attestation)?;
                    Ok(Answer::Enrolled { key: Hex(key), serials: Vec::new() })
                }
                Platform::Android => {
                    let roots: Vec<Vec<u8>> = google_roots.into_iter().map(|root| root.0).collect();
                    let expected = android::Expected::of_bae(
                        &android_signer.0,
                        &roots,
                        &statement,
                        &phone.0,
                        now,
                    );
                    let enrolled =
                        android::enroll(&attestation.0, &expected).map_err(of_attestation)?;
                    Ok(Answer::Enrolled { key: Hex(enrolled.key), serials: enrolled.serials })
                }
            }
        }
        Check::Request { platform, key, relay, challenge, request, signature, apple_team } => {
            let signed = signed::bytes(signed::REQUEST, &relay, &[&challenge.0, &request.0]);
            let counter = match platform {
                Platform::Apple => {
                    let app = apple::app(&apple_team);
                    Some(apple::check_request(&signature.0, &key.0, &app, &signed)?)
                }
                Platform::Android => {
                    android::check_request(&signature.0, &key.0, &signed)?;
                    None
                }
            };
            Ok(Answer::Requested { counter })
        }
        Check::Google { roots, status } => {
            let status: Status = serde_json::from_str(&status)?;
            let revoked = status.entries.into_keys().collect();
            Ok(Answer::Google { roots: google_roots(&roots)?, revoked })
        }
    }
}

/// A signature that does not verify in an attestation is one of its
/// certificates', and not one of the phone's.
fn of_attestation(fault: Fault) -> Fault {
    match fault {
        Fault::Signature(error) => Fault::Certificate(error),
        other => other,
    }
}

/// The keys of the roots in Google's list, a JSON list of certificates in PEM.
fn google_roots(list: &str) -> Result<Vec<Hex>, Fault> {
    let roots: Vec<String> = serde_json::from_str(list)?;
    if roots.is_empty() {
        return Err(Fault::Attestation("Google's list has no root"));
    }
    roots.iter().map(|root| Ok(Hex(Certificate::from_pem(root)?.key()?))).collect()
}

/// Check a signature of the computer whose key is `computer`. Weak keys, for
/// which many signatures verify, are refused, as coven refuses them.
fn check_computer(computer: &[u8], signed: &[u8], signature: &[u8]) -> Result<(), Fault> {
    let key = ed25519_dalek::VerifyingKey::try_from(computer)?;
    Ok(key.verify_strict(signed, &ed25519_dalek::Signature::from_slice(signature)?)?)
}

impl From<Fault> for Answer {
    fn from(fault: Fault) -> Self {
        let reason = match &fault {
            Fault::Signature(_) => Reason::Signature,
            Fault::Attestation(_)
            | Fault::Der(_)
            | Fault::Cbor(_)
            | Fault::RsaKey(_)
            | Fault::Rsa(_)
            | Fault::Certificate(_)
            | Fault::List(_) => Reason::Attestation,
            Fault::OtherApp => Reason::OtherApp,
            Fault::DevelopmentApp => Reason::DevelopmentApp,
            Fault::PhoneNotVerified => Reason::PhoneNotVerified,
        };
        Answer::Refused { reason, why: fault.to_string() }
    }
}

thread_local! {
    static INPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
    static OUTPUT: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) };
}

/// Room for `length` bytes of input, which the JavaScript writes before it
/// calls [`bae_check`].
#[no_mangle]
pub extern "C" fn bae_input(length: usize) -> *mut u8 {
    INPUT.with_borrow_mut(|input| {
        input.clear();
        input.resize(length, 0);
        input.as_mut_ptr()
    })
}

/// Do the check that the input states, and give where the answer is.
#[no_mangle]
pub extern "C" fn bae_check() -> *const u8 {
    let asked: Check = INPUT
        .with_borrow(|input| serde_json::from_slice(input))
        .expect("the JavaScript states a check");
    let answer = check(asked).unwrap_or_else(Answer::from);
    OUTPUT.with_borrow_mut(|output| {
        *output = serde_json::to_vec(&answer).expect("an answer is JSON");
        output.as_ptr()
    })
}

/// The length of the last answer.
#[no_mangle]
pub extern "C" fn bae_output_length() -> usize {
    OUTPUT.with_borrow(Vec::len)
}
