#if DEBUG
    import BaeKit

    extension FakeAppHandle {
        public func deliverSyncIndicator(_ indicator: BridgeSyncIndicator) {
            fakeSync.syncIndicator.values.deliver(indicator)
        }

        public func deliverUploadingLine(_ line: BridgeUploadQueueActivity?) {
            fakeSync.uploadingLine.values.deliver(line)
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
