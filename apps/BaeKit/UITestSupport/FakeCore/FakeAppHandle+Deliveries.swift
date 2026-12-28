#if DEBUG
    import BaeKit

    extension FakeAppHandle {
        public func deliverSyncIndicator(_ indicator: BridgeSyncIndicator) {
            fakeSync.syncIndicator.values.deliver(indicator)
        }

        public func deliverUploadingLine(_ line: BridgeUploadQueueActivity?) {
            fakeSync.uploadingLine.values.deliver(line)
        }

        public func deliverPinningLine(_ line: BridgeDownloadQueueActivity?) {
            fakeSync.pinningLine.values.deliver(line)
        }

        public func deliverMovingToThisDeviceLine(
            _ line: BridgeDownloadQueueActivity?
        ) {
            fakeSync.movingToThisDeviceLine.values.deliver(line)
        }

        public func deliverDownloadingMetadataLine(
            _ line: BridgeMetadataActivity?
        ) {
            fakeSync.metadataLine.values.deliver(line)
        }

        /// Hands the stream of Activity's bars that the app follows `changes`.
        public func deliverActivityBars(_ changes: [BridgeFastValueChange]) {
            guard let bars = fakeSync.activityBars.value else {
                preconditionFailure("the app follows no Activity bars")
            }
            bars.deliver(changes)
        }

        public func deliverSyncStatus(_ status: BridgeSyncStatusSnapshot) {
            fakeSync.deliverStatus(status)
        }

        public func failSyncStatusRead(_ error: BridgeError) {
            fakeSync.syncStatus.values.fail(error)
        }

        public func deliverUploadsPaused(_ paused: Bool) {
            fakeSync.deliverUploadsPaused(paused)
        }

        public func deliverPlayback(_ value: BridgePlaybackValues) {
            fakePlayback.playbackValues.deliver(value)
        }

        public func deliverQueueStatus(_ status: BridgeQueueStatus) {
            fakePlayback.queueStatus.deliver(status)
        }

        public func deliverUpNext(_ entries: [BridgeQueueEntry]) {
            fakePlayback.upNext.deliver(entries)
        }

        public func deliverPreview(_ value: BridgePreviewState) {
            fakePlayback.preview.deliver(value)
        }

        public func deliverTimeline(_ timeline: BridgePlaybackTimeline) {
            fakePlayback.timeline.deliver(timeline)
        }

        public func deliverMedia(_ value: BridgeMediaControlPlayback) {
            fakePlayback.mediaControl.deliver(value)
        }
    }
#endif
