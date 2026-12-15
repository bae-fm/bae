import BaeKit

@MainActor
final class PlaybackValueHandler {
    private let playbackStore: PlaybackStore
    private let castStore: CastStore

    init(
        playbackStore: PlaybackStore,
        castStore: CastStore
    ) {
        self.playbackStore = playbackStore
        self.castStore = castStore
    }

    func apply(_ values: BridgePlaybackValues) {
        playbackStore.applyLevel(volume: values.volume, isMuted: values.isMuted)
        playbackStore.failure = values.failure
        castStore.applyStatus(values.remote)
        playbackStore.apply(values.state)
    }

    func applyQueueStatus(_ status: BridgeQueueStatus) {
        playbackStore.applyQueueStatus(status)
    }

    func applyUpNext(_ entries: [BridgeQueueEntry]) {
        playbackStore.applyUpNext(entries)
    }
}
