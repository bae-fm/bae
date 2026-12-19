import BaeKit
import BaeKitStore
import Observation

/// A heart choice that the view shows until the library finishes writing it.
@MainActor
@Observable
public final class PendingHeart {
    public private(set) var choice: Bool?

    public init() {}

    public func choose(
        _ hearted: Bool,
        write: @escaping (Bool) async -> Void
    ) {
        guard choice == nil else { return }
        choice = hearted
        let sent = UnansweredCommand()
        // Keep the choice even if the person leaves the album before the
        // library finishes writing it.
        Task {
            defer { withExtendedLifetime(sent) {} }
            defer { choice = nil }
            await write(hearted)
        }
    }
}
