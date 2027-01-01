//! What is wrong with an original on the computer that keeps the library, as
//! bae's tables hold it.

use coven::OriginalProblem;

use crate::DbError;

/// The name that a column holds `problem` by, which [`named`] reads back.
pub fn name(problem: OriginalProblem) -> &'static str {
    match problem {
        OriginalProblem::Missing => "Missing",
        OriginalProblem::Changed => "Changed",
        OriginalProblem::PermissionDenied => "PermissionDenied",
        OriginalProblem::Unreadable => "Unreadable",
    }
}

/// The problem that `name` names in `column`.
pub fn named(column: &str, text: &str) -> Result<OriginalProblem, DbError> {
    [
        OriginalProblem::Missing,
        OriginalProblem::Changed,
        OriginalProblem::PermissionDenied,
        OriginalProblem::Unreadable,
    ]
    .into_iter()
    .find(|problem| name(*problem) == text)
    .ok_or_else(|| DbError::unreadable(column, text))
}
