import Foundation

/// The preferences of one test, shot or preview, in a suite whose name no
/// other has: they start empty, and their domain is removed when their last
/// user releases them.
///
/// The suite's name is a path in the temporary directory, so Foundation saves
/// it there. Removing a domain leaves its file, empty, and in the Preferences
/// folder nothing ever deletes one.
public final class ScratchDefaults: UserDefaults, @unchecked Sendable {
    /// The name of the suite these preferences are saved under.
    public let suite: String

    public init() {
        let suite = FileManager.default.temporaryDirectory
            .appendingPathComponent("fm.bae.scratch.\(UUID().uuidString)")
            .path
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
