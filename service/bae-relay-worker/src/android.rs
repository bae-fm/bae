//! Android's hardware key attestation: a chain of certificates that ends at one
//! of Google's roots, whose first certificate says how the phone's hardware
//! made a key, for which app and in which state of the phone.
//! <https://source.android.com/docs/security/features/keystore/attestation>

use crate::certificate::{check_android, tagged, values, Certificate};
use crate::Fault;
use der::asn1::{AnyRef, ObjectIdentifier};
use der::{Decode, Tag};
use p256::ecdsa::signature::Verifier;
use rsa::sha2::{Digest, Sha256};

/// bae's id on Android.
const PACKAGE: &[u8] = b"fm.bae.app";
/// The extension with the description of the key.
const DESCRIPTION: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.6.1.4.1.11129.2.1.17");

/// The entries of a description's lists.
const PURPOSE: u32 = 1;
const ORIGIN: u32 = 702;
const ROOT_OF_TRUST: u32 = 704;
const APPLICATION: u32 = 709;
/// The purpose of a key that signs.
const SIGN: &[u8] = &[2];
/// The origin of a key that the hardware made.
const GENERATED: &[u8] = &[0];
const SOFTWARE: &[u8] = &[0];
/// The state of a phone that started the maker's own system.
const VERIFIED: &[u8] = &[0];
const TRUE: &[u8] = &[0xff];

/// What an enrollment's chain is checked against.
pub(crate) struct Expected<'a> {
    pub(crate) package: &'a [u8],
    /// The SHA-256 of the certificate that signs the app.
    pub(crate) signer: &'a [u8],
    /// The keys of Google's roots.
    pub(crate) roots: &'a [Vec<u8>],
    /// The SHA-256 of the bytes the attestation is for.
    pub(crate) challenge: &'a [u8],
    /// The id the phone gives its key: the SHA-256 of its point.
    pub(crate) phone: &'a [u8],
    pub(crate) now: u64,
}

impl<'a> Expected<'a> {
    pub(crate) fn of_bae(
        signer: &'a [u8],
        roots: &'a [Vec<u8>],
        challenge: &'a [u8],
        phone: &'a [u8],
        now: u64,
    ) -> Self {
        Self { package: PACKAGE, signer, roots, challenge, phone, now }
    }
}

#[derive(Debug)]
pub(crate) struct Enrolled {
    /// The key's point.
    pub(crate) key: Vec<u8>,
    /// The serial numbers of the chain, which Google's list would name.
    pub(crate) serials: Vec<String>,
}

/// Check the chain of a phone's new key: certificates in DER, the key's own
/// first, each after its length in two bytes.
pub(crate) fn enroll(attestation: &[u8], expected: &Expected<'_>) -> Result<Enrolled, Fault> {
    let chain = chain(attestation)?;
    check_android(&chain, expected.roots, expected.now)?;
    let (leaf, issuers) = chain.split_first().ok_or(Fault::Attestation("the chain is empty"))?;
    // A key that the hardware attested can sign a certificate with a
    // description that the key's owner wrote.
    if issuers.iter().any(|issuer| issuer.extension(DESCRIPTION).is_some()) {
        return Err(Fault::Attestation("the chain goes on after the attested key"));
    }
    let description = leaf.extension(DESCRIPTION);
    let description = description.ok_or(Fault::Attestation("the key has no description"))?;
    check_description(AnyRef::from_der(description)?, expected)?;

    let key = leaf.p256_point()?;
    if Sha256::digest(&key).as_slice() != expected.phone {
        return Err(Fault::Attestation("the chain is for another key"));
    }
    Ok(Enrolled { key, serials: chain.iter().map(Certificate::serial).collect() })
}

/// Check that the enrolled key with the point `key` signed `signed`.
pub(crate) fn check_request(signature: &[u8], key: &[u8], signed: &[u8]) -> Result<(), Fault> {
    let key = p256::ecdsa::VerifyingKey::from_sec1_bytes(key)?;
    Ok(key.verify(signed, &p256::ecdsa::Signature::from_der(signature)?)?)
}

fn chain(attestation: &[u8]) -> Result<Vec<Certificate>, Fault> {
    let mut rest = attestation;
    let mut chain = Vec::new();
    while !rest.is_empty() {
        const SHORT: Fault = Fault::Attestation("the chain is cut off");
        let (length, after) = rest.split_first_chunk::<2>().ok_or(SHORT)?;
        let length = usize::from(u16::from_be_bytes(*length));
        let (certificate, after) = after.split_at_checked(length).ok_or(SHORT)?;
        chain.push(Certificate::from_der(certificate)?);
        rest = after;
    }
    Ok(chain)
}

fn check_description(description: AnyRef<'_>, expected: &Expected<'_>) -> Result<(), Fault> {
    let parts = values(description)?;
    let [_, attested_in, _, made_in, challenge, _, software, hardware, ..] = parts.as_slice()
    else {
        return Err(Fault::Attestation("the description is too short"));
    };
    if attested_in.value() == SOFTWARE || made_in.value() == SOFTWARE {
        return Err(Fault::Attestation("the key is in software"));
    }
    if challenge.value() != expected.challenge {
        return Err(Fault::Attestation("the chain is for another challenge"));
    }
    let hardware = values(*hardware)?;
    let purposes = tagged(&hardware, PURPOSE)?.map(values).transpose()?;
    match purposes {
        Some(purposes) if purposes.iter().any(|purpose| purpose.value() == SIGN) => {}
        _ => return Err(Fault::Attestation("the key does not sign")),
    }
    if tagged(&hardware, ORIGIN)?.map(AnyRef::value) != Some(GENERATED) {
        return Err(Fault::Attestation("the hardware did not make the key"));
    }

    let root = tagged(&hardware, ROOT_OF_TRUST)?.map(values).transpose()?;
    match root.as_deref() {
        Some([_, locked, state, ..])
            if locked.header().tag() == Tag::Boolean
                && locked.value() == TRUE
                && state.value() == VERIFIED => {}
        _ => return Err(Fault::PhoneNotVerified),
    }

    let application = tagged(&values(*software)?, APPLICATION)?;
    let application = application.ok_or(Fault::OtherApp)?;
    check_application(AnyRef::from_der(application.value())?, expected)
}

/// Check that the key's owner is the one app, signed by the one certificate.
/// Apps that share a user id are named together.
fn check_application(application: AnyRef<'_>, expected: &Expected<'_>) -> Result<(), Fault> {
    let parts = values(application)?;
    let [packages, signers] = parts.as_slice() else {
        return Err(Fault::Attestation("the app's description has other parts"));
    };
    let packages = values(*packages)?;
    let signers = values(*signers)?;
    let ([package], [signer]) = (packages.as_slice(), signers.as_slice()) else {
        return Err(Fault::OtherApp);
    };
    let package = values(*package)?;
    let name = package.first().ok_or(Fault::Attestation("a package has no name"))?;
    match name.value() == expected.package && signer.value() == expected.signer {
        true => Ok(()),
        false => Err(Fault::OtherApp),
    }
}

#[cfg(test)]
#[path = "android_tests.rs"]
mod tests;
