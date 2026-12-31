//! Checks of the chains that real Android phones gave (tests/data/README.md).

use super::{enroll, Enrolled, Expected};
use crate::Fault;
use der::{Decode, Encode};
use rsa::sha2::{Digest, Sha256};

/// Google's own sample app.
const SAMPLE: App = App {
    package: b"com.google.android.attestation",
    signer: "103938ee4537e59e8ee792f654504fb8346fc6b346d0bbc4415fc339fcfc8ec1",
};
const STORE: App = App {
    package: b"com.android.vending",
    signer: "f0fd6c5b410f25cb25c3b53346c8972fae30f8ee7411df910480ad6b2d60db83",
};

struct App {
    package: &'static [u8],
    signer: &'static str,
}

/// A chain of a phone, the app that asked for it, for what and when.
struct Sample {
    chain: &'static str,
    app: App,
    challenge: Vec<u8>,
    now: u64,
}

impl Sample {
    fn enrolled(&self) -> Result<Enrolled, Fault> {
        let chain: Vec<Vec<u8>> = x509_cert::Certificate::load_pem_chain(self.chain.as_bytes())
            .unwrap()
            .iter()
            .map(|certificate| certificate.to_der().unwrap())
            .collect();
        let leaf = x509_cert::Certificate::from_der(&chain[0]).unwrap();
        let point = leaf.tbs_certificate().subject_public_key_info().subject_public_key.raw_bytes();
        let mut attestation = Vec::new();
        for certificate in &chain {
            attestation.extend(u16::try_from(certificate.len()).unwrap().to_be_bytes());
            attestation.extend(certificate);
        }
        let roots = crate::google_roots(include_str!("../tests/data/google-roots.json")).unwrap();
        let roots: Vec<Vec<u8>> = roots.into_iter().map(|root| root.0).collect();
        enroll(
            &attestation,
            &Expected {
                package: self.app.package,
                signer: &hex::decode(self.app.signer).unwrap(),
                roots: &roots,
                challenge: &self.challenge,
                phone: &Sha256::digest(point),
                now: self.now,
            },
        )
    }
}

/// A key that the phone got over the network, under Google's older root.
fn rsa_root() -> Sample {
    Sample {
        chain: include_str!("../tests/data/android-rsa-root.pem"),
        app: SAMPLE,
        challenge: b"d688d763-6118-4ca6-94b2-e6cd9ed7e4e4".to_vec(),
        now: 1_758_900_700,
    }
}

#[test]
fn a_chain_to_the_rsa_root_enrolls_its_key() {
    let enrolled = rsa_root().enrolled().unwrap();

    assert_eq!(enrolled.key.len(), 65);
    // The serial number of Google's root, as its list of revoked ones writes it.
    assert_eq!(enrolled.serials.len(), 5);
    assert!(enrolled.serials.iter().all(|serial| !serial.starts_with('0')));
}

#[test]
fn a_chain_to_the_p384_root_enrolls_its_key() {
    let sample = Sample {
        chain: include_str!("../tests/data/android-p384-root.pem"),
        app: SAMPLE,
        challenge: b"6417f92c-daef-4cc1-8828-5bb39338ffd5".to_vec(),
        now: 1_771_894_600,
    };

    assert_eq!(sample.enrolled().unwrap().serials.len(), 5);
}

#[test]
fn a_factorys_key_enrolls_after_its_certificates_end() {
    let sample = Sample {
        chain: include_str!("../tests/data/android-factory.pem"),
        app: STORE,
        challenge: hex::decode("3eafe4d5dd0090de5a42b432b42481af5ce29963656b2584c59a492de16d00c9")
            .unwrap(),
        now: 1_798_700_000,
    };

    assert_eq!(sample.enrolled().unwrap().serials.len(), 4);
}

#[test]
fn a_key_from_the_network_is_refused_after_its_certificates_end() {
    let refused = Sample { now: 1_798_700_000, ..rsa_root() }.enrolled();

    assert!(matches!(refused, Err(Fault::Attestation(_))), "{refused:?}");
}

#[test]
fn an_unlocked_phone_is_refused() {
    let refused = Sample {
        chain: include_str!("../tests/data/android-unlocked.pem"),
        app: SAMPLE,
        challenge: b"912895e0-3e19-4327-a0fb-91e2f3f46cdb".to_vec(),
        now: 1_787_857_400,
    }
    .enrolled();

    assert!(matches!(refused, Err(Fault::PhoneNotVerified)), "{refused:?}");
}

#[test]
fn another_apps_key_is_refused() {
    let refused = Sample { app: STORE, ..rsa_root() }.enrolled();

    assert!(matches!(refused, Err(Fault::OtherApp)), "{refused:?}");
}
