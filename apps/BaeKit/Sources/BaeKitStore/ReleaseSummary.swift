import BaeKit
import Foundation

/// Slim per-release projection — what list views (storage manager,
/// release pickers) render one row per release, built from the
/// `BridgeReleaseSummary` their read returned.
///
/// Where a release stands in the upload queue or the download queue (a pin, or
/// moving to This Mac) is not here: it is in the release's storage read and the
/// Storage Manager row's status. How fast its files go is its transfer in
/// `OutboxStore`.
public struct ReleaseSummary: Identifiable, Sendable {
    public let id: String
    /// What the release is made of, each carrier with its count.
    public let media: [BridgeMediaCount]
    /// The same media as core words them: "2×CD", "Vinyl".
    public let mediaTerms: [BridgeFactTerm]
    public let fileCount: Int64
    public let totalSize: UInt64
    /// Reference to this release's own cover image (id + content version), or
    /// `nil` when none is cached. Keyed on the release id so each release
    /// renders its own art; `Artwork` fetches the bytes by id and caches the
    /// decoded image under the version.
    public let cover: BridgeImageRef?

    /// The media in the current locale's words: "2×CD", "Vinyl".
    public func mediaText(
        reportingTo bugReporter: any BridgeBugReporter
    ) -> String {
        PressingText.line(mediaTerms, reportingTo: bugReporter)
    }

    /// Total release size formatted for the current locale, e.g. "350 MB".
    /// The core emits the raw byte count; the UI formats it.
    public var totalSizeText: String {
        totalSize.fileSizeText
    }

    public init(from bridge: BridgeReleaseSummary) {
        id = bridge.id
        media = bridge.media
        mediaTerms = bridge.mediaTerms
        fileCount = bridge.fileCount
        totalSize = bridge.totalSize
        cover = bridge.cover
    }
}
