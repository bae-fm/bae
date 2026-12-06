import BaeKit
import Foundation

@testable import bae

@MainActor
extension PreviewData {
    /// A seek bar's track standing at `positionMs` of `durationMs`.
    static func trackLine(
        positionMs: Int64,
        durationMs: UInt64
    ) -> PlaybackLine {
        PlaybackLine(
            subject: .track("preview-track"),
            positionMs: positionMs,
            durationMs: durationMs,
            moving: false,
            at: Date(timeIntervalSince1970: 0),
            seeks: 0
        )
    }

    /// The parts of the preview track held by the same track's buffer.
    static func trackBuffered(_ ranges: [BridgeTrackSpan])
        -> LatestSource<BridgeTrackBuffered>
    {
        LatestStream.trackBuffered(
            holding: ["preview-track": BridgeTrackBuffered(ranges: ranges)]
        )
        .source(for: "preview-track")
    }
}
