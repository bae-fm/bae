import BaeKit
import BaeKitStore
import Observation

/// A heart choice that the view shows until the library finishes writing it.
@MainActor
@Observable
public final class PendingHeart {
    public private(set) var choice: Bool?

    public init() {}

    /// Shows `hearted` until `write` returns, counted in `unanswered` from
    /// now until the choice no longer shows.
    public func choose(
        _ hearted: Bool,
        counting unanswered: UnansweredCount?,
        write: @escaping (Bool) async -> Void
    ) {
        guard choice == nil else { return }
        choice = hearted
        // Keep the choice even if the person leaves the album before the
        // library finishes writing it.
        UnansweredCommand.task(counting: unanswered) {
            defer { self.choice = nil }
            await write(hearted)
        }
    }
}
