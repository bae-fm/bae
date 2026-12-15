import BaeKit
import Foundation

/// The reads of the tracks a person picks in a list, which core answers in
/// the order the list shows its rows.
public struct TrackListReads: Sendable {
    /// The tracks from the anchor to the target, both included, in the order
    /// `list` shows them: what a shift-click picks.
    public let idsBetween:
        @Sendable (
            _ list: BridgeTrackList, _ anchorId: String, _ targetId: String
        )
            async throws -> [String]
    /// The tracks a person picked in `list`, each once, in the order the list
    /// shows them: what a drop of picked tracks puts where they land.
    public let pickedInOrder:
        @Sendable (_ list: BridgeTrackList, _ trackIds: [String]) async throws
            -> [String]

    public init(
        idsBetween:
            @escaping @Sendable (BridgeTrackList, String, String) async throws
            -> [String] = { _, _, _ in throw StubError.notImplemented },
        pickedInOrder:
            @escaping @Sendable (BridgeTrackList, [String]) async throws
            -> [String] = { _, _ in throw StubError.notImplemented }
    ) {
        self.idsBetween = idsBetween
        self.pickedInOrder = pickedInOrder
    }

    public init(handle: any AppHandleProtocol) {
        self.init(
            idsBetween: {
                try await handle.trackIdsBetween(
                    list: $0,
                    anchorId: $1,
                    targetId: $2
                )
            },
            pickedInOrder: {
                try await handle.pickedTracksInOrder(list: $0, trackIds: $1)
            }
        )
    }
}
