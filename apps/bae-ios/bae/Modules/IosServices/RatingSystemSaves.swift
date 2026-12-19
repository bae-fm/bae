import BaeKit
import Observation

/// Saves the library's rating systems and records which ones are being saved.
/// It lasts as long as the session, so a choices screen opened again during a
/// save still keeps its choices off.
@MainActor
@Observable
public final class RatingSystemSaves {
    public private(set) var saving: Set<BridgeRatedItems> = []
    private let write: @Sendable (BridgeRatedItems, BridgeRatingSystem) async throws -> Void

    nonisolated init(
        write:
            @escaping @Sendable (BridgeRatedItems, BridgeRatingSystem) async throws -> Void
    ) {
        self.write = write
    }

    /// Show the ratings of the items with the system, for everyone in the
    /// library. Only an admin can. `saving` has the items until core answers.
    public func save(_ items: BridgeRatedItems, _ system: BridgeRatingSystem) async throws {
        saving.insert(items)
        defer { saving.remove(items) }
        try await write(items, system)
    }
}
