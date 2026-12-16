#if DEBUG
    import BaeKit

    extension BridgeQueueStatus {
        /// The queue's status with `upNextCount` tracks in Up next, and the
        /// release playing as its context when `hasContext`.
        public static func fake(
            upNextCount: UInt32 = 0,
            hasContext: Bool = false,
            repeatMode: BridgeRepeatMode = .off
        ) -> BridgeQueueStatus {
            BridgeQueueStatus(
                context: hasContext
                    ? BridgePlaybackContext(kind: .release, sourceTitle: nil)
                    : nil,
                shuffled: false,
                repeatMode: repeatMode,
                hasNext: hasContext || upNextCount > 0,
                hasPrevious: false,
                upNextCount: upNextCount,
                isEmpty: !hasContext && upNextCount == 0
            )
        }
    }
#endif
