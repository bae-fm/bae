//! Why reading a candidate's document was refused: the candidate or its file
//! left the scan, or the file is no document.

use bae_diagnostics::kind_only_error;

/// Why reading a candidate's document was refused.
#[derive(Debug, thiserror::Error)]
pub enum DocumentRefusal {
    /// The candidate left the scan after the person opened it.
    #[error("{0} is not a stored candidate")]
    CandidateGone(crate::CandidateKey),
    /// The file left the candidate after the person opened it.
    #[error("{candidate} holds no file {file}")]
    FileGone { candidate: crate::CandidateKey, file: String },
    /// The candidate lists only documents and track sheets to read, so
    /// another file is bae's own fault.
    #[error("{0} is not a document")]
    NotADocument(String),
}

kind_only_error!(DocumentRefusal { CandidateGone, FileGone, NotADocument });
