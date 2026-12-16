import Foundation
import XCTest

extension HostedScreen {
    /// A device preferences store of its own that starts empty, removed when
    /// `test` ends.
    static func preferencesStore(for test: XCTestCase) -> UserDefaults {
        let suite = "hosted-\(UUID().uuidString)"
        guard let defaults = UserDefaults(suiteName: suite) else {
            preconditionFailure("a preferences store named \(suite) opens")
        }
        test.addTeardownBlock { defaults.removePersistentDomain(forName: suite) }
        return defaults
    }
}
