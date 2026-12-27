#if DEBUG
    import BaeKit

    extension BridgeQueueStatus {
        /// The queue's status with tracks in Up next when `hasUpNext`, and
        /// the release playing as its context when `hasContext`.
        public static func fake(
            hasUpNext: Bool = false,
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
                hasNext: repeatMode != .off || hasContext || hasUpNext,
                hasPrevious: hasPrevious,
                isEmpty: !hasContext && !hasUpNext
            )
        }
    }
#endif
