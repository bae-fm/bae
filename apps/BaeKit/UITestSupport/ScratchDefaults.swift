import Foundation

/// The preferences of one test, shot or preview, in a suite whose name no
/// other has: they start empty, and their domain is removed when their last
/// user releases them.
public final class ScratchDefaults: UserDefaults, @unchecked Sendable {
    /// The name of the suite these preferences are saved under.
    public let suite: String

    public init() {
        let suite = "fm.bae.scratch.\(UUID().uuidString)"
        self.suite = suite
        // Foundation refuses the app's own bundle id and the global domain
        // as a suite name, and a name made here is neither.
        // swiftlint:disable:next force_unwrapping
        super.init(suiteName: suite)!
    }

    deinit {
        removePersistentDomain(forName: suite)
    }
}
