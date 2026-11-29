import Foundation

/// The pin queue holds one entry for each release, so a release's id names
/// its entry.
extension BridgeDownloadOp: Identifiable {
    public var id: String { releaseId }
}
