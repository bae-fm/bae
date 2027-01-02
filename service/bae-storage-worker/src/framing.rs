//! JSON with bytes after it, as the module and its JavaScript exchange it: the
//! JSON's length in 4 bytes, little end first, the JSON, and the bytes.

use serde::{de::DeserializeOwned, Serialize};

const LENGTH: usize = 4;

/// `json` and `body` in one piece.
pub(crate) fn framed(json: &impl Serialize, body: &[u8]) -> Vec<u8> {
    let json = serde_json::to_vec(json).expect("what the module says is JSON");
    let length = u32::try_from(json.len()).expect("what the module says is short");
    let mut framed = Vec::with_capacity(LENGTH + json.len() + body.len());
    framed.extend_from_slice(&length.to_le_bytes());
    framed.extend_from_slice(&json);
    framed.extend_from_slice(body);
    framed
}

/// The JSON and the bytes of one piece, which the JavaScript made.
pub(crate) fn read<T: DeserializeOwned>(framed: &[u8]) -> (T, &[u8]) {
    let (length, rest) = framed.split_first_chunk::<LENGTH>().expect("the JavaScript's length");
    let (json, body) = rest.split_at(u32::from_le_bytes(*length) as usize);
    (serde_json::from_slice(json).expect("the JavaScript's JSON"), body)
}

/// Put `bytes` after their length.
pub(crate) fn put(list: &mut Vec<u8>, bytes: &[u8]) {
    let length = u32::try_from(bytes.len()).expect("a record is short");
    list.extend_from_slice(&length.to_le_bytes());
    list.extend_from_slice(bytes);
}

/// Take the next bytes of a list that [`put`]'s counterpart in the JavaScript
/// made.
pub(crate) fn take<'a>(list: &mut &'a [u8]) -> &'a [u8] {
    let (length, rest) = list.split_first_chunk::<LENGTH>().expect("the JavaScript's length");
    let (bytes, rest) = rest.split_at(u32::from_le_bytes(*length) as usize);
    *list = rest;
    bytes
}
