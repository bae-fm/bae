import BaeKit

/// A failed release selection belongs to the row the person picked.
/// `release` identifies that row by the release the row shows first. The
/// failure does not belong to the candidate's metadata draft or to the search
/// as a whole.
public struct ReleaseSelectionFailure: Equatable, Sendable {
    let release: BridgeLookupRef
    public let error: DisplayError

    /// Whether `pressing` is the row the person picked when the selection
    /// failed.
    public func matches(_ pressing: Pressing) -> Bool {
        pressing.link.record == release
    }
}

/// What one candidate's metadata pick is doing: the application that core has
/// yet to answer, or how the last pick of a release failed.
enum CandidateMetadataApplication: Equatable {
    case applying(CandidateMetadataApplicationSession)
    case failed(ReleaseSelectionFailure)

    /// This application where a row of Find online shows it: a release's
    /// pick that core reads, or one that failed. `nil` for an application
    /// that picks no release.
    var shownOnARow: Self? {
        switch self {
        case .applying(let session):
            if case .pick = session.application {
                self
            }
            else {
                nil
            }
        case .failed: self
        }
    }
}
