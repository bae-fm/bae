#if DEBUG
    import BaeKit

    extension BridgeQueueStatus {
        /// The queue's status with `upNextCount` tracks in Up next, and the
        /// release playing as its context when `hasContext`.
        public static func fake(
            upNextCount: UInt32 = 0,
            hasContext: Bool = false,
            repeatMode: BridgeRepeatMode = .off,
            shuffled: Bool = false,
            sourceTitle: String? = nil,
            hasPrevious: Bool = false
        ) -> BridgeQueueStatus {
            BridgeQueueStatus(
                context: hasContext
                    ? BridgePlaybackContext(
                        kind: .release,
                        sourceTitle: sourceTitle
                    )
                    : nil,
                shuffled: shuffled,
                repeatMode: repeatMode,
                hasNext: repeatMode != .off || hasContext || upNextCount > 0,
                hasPrevious: hasPrevious,
                upNextCount: upNextCount,
                isEmpty: !hasContext && upNextCount == 0
            )
        }
    }
#endif
