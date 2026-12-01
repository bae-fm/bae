//! The credits a release's detail lists, as
//! [`ReleaseCredits`](super::credit_fragments::ReleaseCredits) writes them:
//! by role, the artists who hold a role over the same tracks as one row.

use super::*;

/// The release's credit rows, in the order it lists them, as
/// [`ReleaseCredits`](super::credit_fragments::ReleaseCredits) wrote them
/// into its document `json`.
pub(super) fn credit_rows_of_json(json: &str) -> Result<Vec<DbCreditRow>, DbError> {
    Ok(super::details_rows::details_credits_of_json(json)?
        .into_iter()
        .map(|credit| DbCreditRow {
            role: credit.role,
            artists: credit.people.into_iter().map(|person| person.name).collect(),
            tracks: credit.tracks.into_iter().map(|place| place.position).collect(),
        })
        .collect())
}
