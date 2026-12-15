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

/// What one candidate's metadata pick is doing: the source still being read
/// into its draft, or how the last read of it failed.
enum CandidateMetadataApplication: Equatable {
    case applying(CandidateMetadataApplicationSession)
    case failed(ReleaseSelectionFailure)
}
