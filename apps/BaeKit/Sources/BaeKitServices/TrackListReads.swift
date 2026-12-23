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

    public init(
        idsBetween:
            @escaping @Sendable (BridgeTrackList, String, String) async throws
            -> [String] = { _, _, _ in throw StubError.notImplemented }
    ) {
        self.idsBetween = idsBetween
    }

    public init(handle: any AppHandleProtocol) {
        self.init(
            idsBetween: {
                try await handle.trackIdsBetween(
                    list: $0,
                    anchorId: $1,
                    targetId: $2
                )
            }
        )
    }
}
