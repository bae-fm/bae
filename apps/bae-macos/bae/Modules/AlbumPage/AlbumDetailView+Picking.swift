import BaeKit
import MacServices

extension AlbumDetailView {
    /// What the album's track menus do with the picked tracks. Each action
    /// sends the picked track ids to core in no order, and core plays or
    /// queues them in the order their release lists them.
    var trackPicking: TrackPicking {
        TrackPicking(
            onExtend: { targetId in
                uiStore.pickedTracks.extend(
                    to: targetId,
                    readRange: {
                        try await library.trackListReads.idsBetween(
                            .release,
                            $0,
                            $1
                        )
                    },
                    counting: commandCount,
                    onFailure: uiStore.showError
                )
            },
            actions: PickedTrackActions(
                onPlay: { playback.playPickedTracks(.release, $0) },
                onAddNext: { queue.addPickedNext(.release, $0) },
                onAddToQueue: { queue.addPickedToQueue(.release, $0) }
            )
        )
    }
}
