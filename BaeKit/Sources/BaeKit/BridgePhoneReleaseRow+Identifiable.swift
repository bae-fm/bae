import Foundation

/// The Releases page lists each release once, so a release's id names its row.
extension BridgePhoneReleaseRow: Identifiable {
    public var id: String { releaseId }
}
