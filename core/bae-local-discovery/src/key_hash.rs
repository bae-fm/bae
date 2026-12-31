//! What a computer is announced and looked for under.

use sha2::{Digest, Sha256};

use crate::advert::{ServiceAdvert, ServiceType};

/// The service type of a computer that keeps a library.
pub(crate) const COMPUTER: ServiceType = ServiceType::new("_bae._tcp");

/// The key of the TXT record's one entry, whose value is the hash.
const TXT_KEY: &str = "key";

/// The SHA-256 hash of a computer's public key, in lower-case hex. A device
/// that knows the key finds the computer by it, and it tells nobody else
/// whose computer it is.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KeyHash(String);

impl KeyHash {
    pub fn of(public_key: &[u8]) -> Self {
        Self(hex::encode(Sha256::digest(public_key)))
    }

    /// Whether `advert` announces the computer with this key.
    pub(crate) fn announced_by(&self, advert: &ServiceAdvert) -> bool {
        advert.txt.get(TXT_KEY) == Some(&self.0)
    }

    /// The label the announcement's instance and host take: the hash's first
    /// half, since a DNS label has at most 63 bytes and the hash is 64.
    #[cfg(desktop)]
    pub(crate) fn label(&self) -> &str {
        &self.0[..32]
    }

    /// The TXT record of the announcement.
    #[cfg(desktop)]
    pub(crate) fn txt(&self) -> [(&'static str, &str); 1] {
        [(TXT_KEY, self.0.as_str())]
    }
}
