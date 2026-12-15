//! bae's sync boundary around coven.
//!
//! coven owns sync, keys, storage and database connections; bae's shared
//! rows, the columns that reference coven's files and its kinds of file are
//! declared with the schema, in `bae_records::synced`.

/// What a code a person entered holds: typed in the groups it shows in or
/// pasted, as [`bae_members::membership::entered`] reads it.
pub fn decode_code_info(text: &str) -> Result<coven::CodeInfo, coven::CodeError> {
    coven::decode_code_info(&bae_members::membership::entered(text))
}
