//! The exact bytes that a computer or a phone signs for the relay (spec/bae.md
//! §12.3).

/// The bytes that prove a computer's key: over the challenge.
pub(crate) const COMPUTER: &str = "bae relay computer";
/// A computer's agreement to one phone: over the challenge and the phone's id.
pub(crate) const AGREEMENT: &str = "bae relay agreement";
/// What a phone's attestation is made for: the challenge.
pub(crate) const ENROLLMENT: &str = "bae relay enrollment";
/// A phone's request: over the challenge and the request without its signature.
pub(crate) const REQUEST: &str = "bae relay request";

/// `label`, a zero byte, the relay's name after its length in one byte, and
/// `fields` one after the other. Each label has fields of fixed lengths but for
/// its last, so no two statements have the same bytes.
pub(crate) fn bytes(label: &str, relay: &str, fields: &[&[u8]]) -> Vec<u8> {
    let length = u8::try_from(relay.len()).expect("a domain name has at most 253 bytes");
    let mut signed = Vec::from(label.as_bytes());
    signed.push(0);
    signed.push(length);
    signed.extend_from_slice(relay.as_bytes());
    for field in fields {
        signed.extend_from_slice(field);
    }
    signed
}
