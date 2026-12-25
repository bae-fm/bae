import BaeKit

#if DEBUG
    @MainActor
    final class AppServiceTestAccess {
        private let playbackStore: PlaybackStore
        private let castStore: CastStore

        init(playbackStore: PlaybackStore, castStore: CastStore) {
            self.playbackStore = playbackStore
            self.castStore = castStore
        }

        var state: AppServiceTestState {
            AppServiceTestState(
                nowPlaying: playbackStore.nowPlaying,
                failure: playbackStore.failure,
                manualQueue: playbackStore.manualQueue,
                receivers: castStore.receivers,
                listsNothing: castStore.listsNothing,
                castingDevice: castStore.castingDevice,
                castingDeviceName: castStore.castingDeviceName,
                receiverWithoutVolume: castStore.receiverWithoutVolume
            )
        }
    }
#endif
