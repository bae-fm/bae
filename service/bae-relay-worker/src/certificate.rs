//! X.509 certificates and the chains that the two vendors sign.

use crate::Fault;
use der::asn1::{AnyRef, ObjectIdentifier};
use der::{Decode, DecodePem, Encode, Reader, SliceReader, Tag, TagNumber};
use p256::ecdsa::signature::hazmat::PrehashVerifier;
use rsa::pkcs8::DecodePublicKey;
use rsa::sha2::{Digest, Sha256, Sha384, Sha512};

const ECDSA_SHA256: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.10045.4.3.2");
const ECDSA_SHA384: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.10045.4.3.3");
const RSA_SHA256: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.1.11");
const RSA_SHA384: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.1.12");
const RSA_SHA512: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.113549.1.1.13");
const EC_KEY: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.10045.2.1");
const P256: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.2.840.10045.3.1.7");
const P384: ObjectIdentifier = ObjectIdentifier::new_unwrap("1.3.132.0.34");
/// The attribute of a name that has a serial number.
const SERIAL_NUMBER: ObjectIdentifier = ObjectIdentifier::new_unwrap("2.5.4.5");

pub(crate) struct Certificate {
    fields: x509_cert::Certificate,
    /// The part that its issuer signed, as it came.
    signed: Vec<u8>,
}

impl Certificate {
    pub(crate) fn from_der(bytes: &[u8]) -> Result<Self, Fault> {
        let mut parts = SliceReader::new(AnyRef::from_der(bytes)?.value())?;
        Ok(Self {
            signed: parts.tlv_bytes()?.to_vec(),
            fields: x509_cert::Certificate::from_der(bytes)?,
        })
    }

    pub(crate) fn from_pem(text: &str) -> Result<Self, Fault> {
        Self::from_der(&x509_cert::Certificate::from_pem(text)?.to_der()?)
    }

    /// The certificate's key as its SubjectPublicKeyInfo, which names a root:
    /// a vendor may sign a new certificate for the same key.
    pub(crate) fn key(&self) -> Result<Vec<u8>, Fault> {
        Ok(self.fields.tbs_certificate().subject_public_key_info().to_der()?)
    }

    /// The certificate's key as an uncompressed point of P-256.
    pub(crate) fn p256_point(&self) -> Result<Vec<u8>, Fault> {
        match self.public_key()? {
            PublicKey::P256(key) => Ok(key.to_sec1_point(false).as_bytes().to_vec()),
            PublicKey::P384(_) | PublicKey::Rsa(_) => {
                Err(Fault::Attestation("the phone's key is not one of P-256"))
            }
        }
    }

    /// The serial number as Google's list writes it: hexadecimal, with no zeros
    /// before it.
    pub(crate) fn serial(&self) -> String {
        let written = hex::encode(self.fields.tbs_certificate().serial_number().as_bytes());
        written.trim_start_matches('0').to_string()
    }

    /// The contents of the extension `id`.
    pub(crate) fn extension(&self, id: ObjectIdentifier) -> Option<&[u8]> {
        let mut extensions = self.fields.tbs_certificate().extensions()?.iter();
        let found = extensions.find(|extension| extension.extn_id == id)?;
        Some(found.extn_value.as_bytes())
    }

    /// Whether the subject's name has a serial number, as the certificate that
    /// signs the keys a factory put into phones does.
    fn names_a_serial_number(&self) -> bool {
        let subject = self.fields.tbs_certificate().subject();
        subject.iter().any(|attribute| attribute.oid == SERIAL_NUMBER)
    }

    fn check_time(&self, now: u64) -> Result<(), Fault> {
        let validity = self.fields.tbs_certificate().validity();
        let from = validity.not_before.to_unix_duration().as_secs();
        let to = validity.not_after.to_unix_duration().as_secs();
        if (from..=to).contains(&now) {
            Ok(())
        } else {
            Err(Fault::Attestation("a certificate is not valid now"))
        }
    }

    fn public_key(&self) -> Result<PublicKey, Fault> {
        let info = self.fields.tbs_certificate().subject_public_key_info();
        if info.algorithm.oid != EC_KEY {
            let key = rsa::PublicKey::from_public_key_der(&info.to_der()?)?;
            return Ok(PublicKey::Rsa(key));
        }
        let curve = info.algorithm.parameters.as_ref();
        let curve = curve.ok_or(Fault::Attestation("a key names no curve"))?;
        let point = info.subject_public_key.raw_bytes();
        match curve.decode_as::<ObjectIdentifier>()? {
            P256 => Ok(PublicKey::P256(p256::ecdsa::VerifyingKey::from_sec1_bytes(point)?)),
            P384 => Ok(PublicKey::P384(p384::ecdsa::VerifyingKey::from_sec1_bytes(point)?)),
            _ => Err(Fault::Attestation("a key is of another curve")),
        }
    }

    fn check_signature(&self, issuer: &Certificate) -> Result<(), Fault> {
        if self.fields.tbs_certificate().issuer() != issuer.fields.tbs_certificate().subject() {
            return Err(Fault::Attestation("a certificate names another issuer"));
        }
        let signature = self.fields.signature().raw_bytes();
        let algorithm = self.fields.signature_algorithm().oid;
        match (issuer.public_key()?, algorithm) {
            (PublicKey::P256(key), ECDSA_SHA256 | ECDSA_SHA384) => key.verify_prehash(
                &self.signed_digest(algorithm == ECDSA_SHA384),
                &p256::ecdsa::Signature::from_der(signature)?,
            )?,
            (PublicKey::P384(key), ECDSA_SHA256 | ECDSA_SHA384) => key.verify_prehash(
                &self.signed_digest(algorithm == ECDSA_SHA384),
                &p384::ecdsa::Signature::from_der(signature)?,
            )?,
            (PublicKey::Rsa(key), RSA_SHA256) => {
                let digest = Sha256::digest(&self.signed);
                key.verify(rsa::Pkcs1v15Sign::new::<Sha256>(), &digest, signature)?;
            }
            (PublicKey::Rsa(key), RSA_SHA384) => {
                let digest = Sha384::digest(&self.signed);
                key.verify(rsa::Pkcs1v15Sign::new::<Sha384>(), &digest, signature)?;
            }
            (PublicKey::Rsa(key), RSA_SHA512) => {
                let digest = Sha512::digest(&self.signed);
                key.verify(rsa::Pkcs1v15Sign::new::<Sha512>(), &digest, signature)?;
            }
            _ => return Err(Fault::Attestation("a certificate has another kind of signature")),
        }
        Ok(())
    }

    fn signed_digest(&self, longer: bool) -> Vec<u8> {
        match longer {
            true => Sha384::digest(&self.signed).to_vec(),
            false => Sha256::digest(&self.signed).to_vec(),
        }
    }
}

enum PublicKey {
    P256(p256::ecdsa::VerifyingKey),
    P384(p384::ecdsa::VerifyingKey),
    Rsa(rsa::PublicKey),
}

/// Check Apple's `chain`, from the phone's certificate to the one that `root`
/// signed.
pub(crate) fn check_apple(
    chain: &[Certificate],
    root: &Certificate,
    now: u64,
) -> Result<(), Fault> {
    let issuers = chain.iter().skip(1).chain([root]);
    for (certificate, issuer) in chain.iter().zip(issuers) {
        certificate.check_signature(issuer)?;
        certificate.check_time(now)?;
    }
    Ok(())
}

/// Check Android's `chain`, from the phone's certificate to a root whose key is
/// one of `roots`.
///
/// Google asks to trust the keys that a factory put into phones after their
/// certificates' end, as nobody can replace them, and to refuse a key that a
/// phone gets over the network after its end. The phone itself writes the times
/// of the first certificate.
/// <https://developer.android.com/privacy-and-security/security-key-attestation>
pub(crate) fn check_android(
    chain: &[Certificate],
    roots: &[Vec<u8>],
    now: u64,
) -> Result<(), Fault> {
    let [_, middle @ .., last, root] = chain else {
        return Err(Fault::Attestation("the chain is too short"));
    };
    if !roots.contains(&root.key()?) {
        return Err(Fault::Attestation("the chain ends at another root"));
    }
    for (certificate, issuer) in chain.iter().zip(chain.iter().skip(1)) {
        certificate.check_signature(issuer)?;
    }
    if !last.names_a_serial_number() {
        for certificate in middle.iter().chain([last]) {
            certificate.check_time(now)?;
        }
    }
    Ok(())
}

/// The values that a DER sequence or set contains.
pub(crate) fn values(of: AnyRef<'_>) -> Result<Vec<AnyRef<'_>>, Fault> {
    let mut reader = SliceReader::new(of.value())?;
    let mut values = Vec::new();
    while !reader.is_finished() {
        values.push(AnyRef::decode(&mut reader)?);
    }
    Ok(values)
}

/// The value inside the one of `values` that has the context's tag `number`.
pub(crate) fn tagged<'a>(values: &[AnyRef<'a>], number: u32) -> Result<Option<AnyRef<'a>>, Fault> {
    let tag = Tag::ContextSpecific { constructed: true, number: TagNumber(number) };
    match values.iter().find(|value| value.header().tag() == tag) {
        Some(value) => Ok(Some(AnyRef::from_der(value.value())?)),
        None => Ok(None),
    }
}
