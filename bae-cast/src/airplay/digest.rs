//! HTTP Digest authentication (RFC 2617, without `qop`), which a receiver
//! with a password asks for on its RTSP requests: an AirPlay 2 receiver after
//! pair-verify, at SETUP, and an AirPlay 1 receiver on any request.
//!
//! The answer is OwnTone's (`src/outputs/airplay.c:721-820`, `raop.c:879-990`):
//! `response = MD5(MD5(user ":" realm ":" password) ":" nonce ":" MD5(method
//! ":" uri))`, with an empty username and lowercase hex, except for a
//! first-generation AirPort Express ([`DigestStyle::AirPortExpress`]).

use std::collections::HashSet;

use md5::{Digest, Md5};

/// How a receiver wants its Digest answer written: the username and the case
/// of the hex.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DigestStyle {
    /// An empty username and lowercase hex.
    Standard,
    /// The username `iTunes` and capital hex, which a first-generation AirPort
    /// Express wants (OwnTone `raop.c:894-915`, `:2220-2224`, `:4392-4394`).
    AirPortExpress,
}

impl DigestStyle {
    fn username(self) -> &'static str {
        match self {
            DigestStyle::Standard => "",
            DigestStyle::AirPortExpress => "iTunes",
        }
    }

    fn hex(self, bytes: impl AsRef<[u8]>) -> String {
        match self {
            DigestStyle::Standard => hex::encode(bytes),
            DigestStyle::AirPortExpress => hex::encode_upper(bytes),
        }
    }
}

/// The password a receiver asks for as HTTP Digest, with how it wants the
/// answer written.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct DigestPassword {
    pub(crate) password: String,
    pub(crate) style: DigestStyle,
}

/// The password is a secret: debug output names the style only.
impl std::fmt::Debug for DigestPassword {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("DigestPassword").field("style", &self.style).finish_non_exhaustive()
    }
}

/// What a 401 means to a sender that holds a password.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Unauthorized {
    /// The first 401: the receiver's challenge is kept, and the request goes
    /// again with the answer.
    Challenged,
    /// A 401 after the receiver was answered: it refuses the password.
    Refused,
    /// The first 401 states no Digest challenge bae can read.
    Unreadable,
}

/// A password, and the challenge that asked for it once the receiver has
/// asked: every later request carries the answer to it.
pub(crate) struct DigestAnswer {
    password: DigestPassword,
    challenge: Option<DigestChallenge>,
}

impl DigestAnswer {
    pub(crate) fn new(password: DigestPassword) -> Self {
        DigestAnswer { password, challenge: None }
    }

    /// The `Authorization` value for a `method` request to `uri`, once the
    /// receiver has challenged.
    pub(crate) fn authorization(&self, method: &str, uri: &str) -> Option<String> {
        let DigestPassword { password, style } = &self.password;
        Some(self.challenge.as_ref()?.authorization(*style, password, method, uri))
    }

    /// Take what a 401 means, given its `WWW-Authenticate` header: the first
    /// one keeps the challenge it states.
    pub(crate) fn unauthorized(&mut self, www_authenticate: Option<&str>) -> Unauthorized {
        if self.challenge.is_some() {
            return Unauthorized::Refused;
        }
        match www_authenticate.and_then(DigestChallenge::from_header) {
            Some(challenge) => {
                self.challenge = Some(challenge);
                Unauthorized::Challenged
            }
            None => Unauthorized::Unreadable,
        }
    }
}

/// The `realm` and `nonce` a receiver's `WWW-Authenticate: Digest …` states.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DigestChallenge {
    realm: String,
    nonce: String,
}

impl DigestChallenge {
    /// Read one Digest challenge from a WWW-Authenticate value. Missing
    /// required parameters or malformed parameters make it unreadable.
    pub(crate) fn from_header(value: &str) -> Option<Self> {
        let (scheme, mut params) = value.trim_start_matches([' ', '\t']).split_once([' ', '\t'])?;
        if !scheme.eq_ignore_ascii_case("Digest") {
            return None;
        }
        let mut realm = None;
        let mut nonce = None;
        let mut names = HashSet::new();
        loop {
            // HTTP lists permit recipients to ignore empty list elements.
            params = params.trim_start_matches([' ', '\t', ',']);
            if params.is_empty() {
                break;
            }
            let (name, rest) = token(params);
            if name.is_empty() {
                return None;
            }
            let rest = rest.trim_start_matches([' ', '\t']);
            let Some(value) = rest.strip_prefix('=') else {
                // A token followed by space and credentials starts another
                // scheme. A bare name here cannot supply a parameter value.
                if !token(rest).0.is_empty() {
                    break;
                }
                return None;
            };
            let name = name.to_ascii_lowercase();
            let (value, rest) = parameter_value(value.trim_start_matches([' ', '\t']))?;
            match name.as_str() {
                "realm" => realm = Some(value),
                "nonce" => nonce = Some(value),
                _ => {}
            }
            if !names.insert(name) {
                return None;
            }
            let rest = rest.trim_start_matches([' ', '\t']);
            if rest.is_empty() {
                break;
            }
            params = rest.strip_prefix(',')?;
        }
        Some(DigestChallenge { realm: realm?, nonce: nonce? })
    }

    /// The `Authorization` value that answers this challenge with `password`
    /// for a `method` request to `uri`, written as `style` says.
    pub(crate) fn authorization(
        &self,
        style: DigestStyle,
        password: &str,
        method: &str,
        uri: &str,
    ) -> String {
        let user = style.username();
        let md5_hex = |text: &str| style.hex(Md5::digest(text.as_bytes()));
        let credentials = md5_hex(&format!("{user}:{}:{password}", self.realm));
        let request = md5_hex(&format!("{method}:{uri}"));
        let response = md5_hex(&format!("{credentials}:{}:{request}", self.nonce));
        let quote = |value: &str| value.replace('\\', "\\\\").replace('"', "\\\"");
        format!(
            "Digest username=\"{user}\", realm=\"{}\", nonce=\"{}\", uri=\"{}\", response=\"{response}\"",
            quote(&self.realm), quote(&self.nonce), quote(uri)
        )
    }
}

fn token(input: &str) -> (&str, &str) {
    let length = input
        .bytes()
        .take_while(|byte| byte.is_ascii_alphanumeric() || b"!#$%&'*+-.^_\x60|~".contains(byte))
        .count();
    input.split_at(length)
}

/// Read one HTTP auth parameter value and leave its separator to the caller.
fn parameter_value(input: &str) -> Option<(String, &str)> {
    let Some(quoted) = input.strip_prefix('"') else {
        let (value, rest) = token(input);
        return (!value.is_empty()).then(|| (value.to_string(), rest));
    };

    let mut chars = quoted.chars();
    let mut value = String::new();
    while let Some(ch) = chars.next() {
        let ch = match ch {
            '"' => return Some((value, chars.as_str())),
            '\\' => chars.next()?,
            ch => ch,
        };
        if ch != '\t' && (ch < ' ' || ch == '\x7f') {
            return None;
        }
        value.push(ch);
    }
    None
}

#[cfg(test)]
#[path = "digest_tests.rs"]
mod tests;
