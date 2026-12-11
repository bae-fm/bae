import BaeKit
import BaeKitServices
import BaeKitStore
import Foundation

@testable import MacServices

@MainActor
extension PreviewData {
    /// A store whose track stands at `positionMs` of `durationMs`.
    public static func playbackStore(
        positionMs: Int64,
        durationMs: UInt64
    ) -> PlaybackStore {
        let store = PlaybackStore()
        store.applyTimeline(
            BridgePlaybackTimeline(
                library: BridgeTimelinePoint(
                    trackId: "preview-track",
                    positionMs: positionMs,
                    durationMs: durationMs,
                    moving: false,
                    atMs: 0,
                    seeks: 0
                ),
                preview: nil
            )
        )
        return store
    }

    /// A seek bar's track standing at `positionMs` of `durationMs`.
    public static func trackLine(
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
    public static func trackBuffered(_ ranges: [BridgeTrackSpan])
        -> LatestSource<BridgeTrackBuffered>
    {
        LatestStream.trackBuffered(
            holding: ["preview-track": BridgeTrackBuffered(ranges: ranges)]
        )
        .source(for: "preview-track")
    }
}
