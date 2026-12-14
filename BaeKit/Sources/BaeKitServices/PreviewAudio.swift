import BaeBridge
import BaeKit
import Foundation

#if os(macOS)
    /// Import-flow preview audio — the in-place playback of candidate
    /// audio files in the import inspector. Distinct from `Playback`,
    /// which drives the library's now-playing track. The backing bridge
    /// methods are desktop-only and absent from the iOS bindings, so the whole
    /// type is gated to macOS.
    public final class PreviewAudio: Sendable, Observable {
        public let previewPlay:
            @Sendable (_ target: BridgePreviewTarget) throws -> Void
        public let previewStop: @Sendable () -> Void
        public let previewTogglePause: @Sendable () -> Void
        /// Pause the preview (`true`) or play it on (`false`); one already so
        /// stays so.
        public let previewSetPaused: @Sendable (_ paused: Bool) -> Void
        public let previewSeekByRatio: @Sendable (_ ratio: Double) -> Void

        public init(
            previewPlay:
                @escaping @Sendable (BridgePreviewTarget) throws -> Void = {
                    _ in
                },
            previewStop: @escaping @Sendable () -> Void = {},
            previewTogglePause: @escaping @Sendable () -> Void = {},
            previewSetPaused: @escaping @Sendable (Bool) -> Void = { _ in },
            previewSeekByRatio: @escaping @Sendable (Double) -> Void = { _ in }
        ) {
            self.previewPlay = previewPlay
            self.previewStop = previewStop
            self.previewTogglePause = previewTogglePause
            self.previewSetPaused = previewSetPaused
            self.previewSeekByRatio = previewSeekByRatio
        }

        public convenience init(handle: any AppHandleProtocol) {
            self.init(
                previewPlay: { try handle.playback().previewPlay(target: $0) },
                previewStop: { handle.playback().previewStop() },
                previewTogglePause: { handle.playback().previewTogglePause() },
                previewSetPaused: {
                    handle.playback().previewSetPaused(paused: $0)
                },
                previewSeekByRatio: {
                    handle.playback().previewSeekByRatio(ratio: $0)
                }
            )
        }

        #if DEBUG
            // periphery:ignore
            public static func stub() -> PreviewAudio { PreviewAudio() }
        #endif
    }
#endif
