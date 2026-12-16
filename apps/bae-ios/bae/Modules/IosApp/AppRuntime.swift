import Foundation

/// What a debug launch's environment asks of it: a UI test's launch names
/// itself, and may ask for a library and the fixture that library holds.
public enum AppRuntime {
    /// Whether the full player slides in and out. A UI test's launch turns
    /// the slide off, so the player is open when it exists and the test
    /// never waits for a slide to end.
    static func animatesFullPlayer(environment: [String: String]) -> Bool {
        #if DEBUG
        return !isUITesting(environment: environment)
        #else
        return true
        #endif
    }

    #if DEBUG
    /// A UI test's launch, whose bae directory is a fresh temporary
    /// folder and whose keys stay in an in-memory keychain.
    public static func isUITesting(environment: [String: String]) -> Bool {
        environment["BAE_UI_TESTING"] == "1"
    }

    /// The test bundle supplies the screens and library for this launch.
    public static func hostsFakeInteractions(environment: [String: String]) -> Bool {
        environment["BAE_HOSTED_FAKE_INTERACTIONS"] == "1"
    }

    /// The launch creates a library when the device has none.
    static func createsLibraryForUITesting(
        environment: [String: String]
    ) -> Bool {
        environment["BAE_UI_TESTING_CREATE_LIBRARY"] == "1"
    }

    /// The JSON file naming the state a UI test opens the app on, which
    /// bae-app-base's `LibraryFixture` reads. A relative path names a file
    /// in the app's bundle, which a sandboxed app can read: the hosted
    /// tests' bundle, which the app's bundle holds, carries its own fixture
    /// (apps/bae-ios/bae/project.yml).
    static func libraryFixtureForUITesting(
        environment: [String: String]
    ) -> String? {
        guard let path = environment["BAE_UI_TESTING_LIBRARY_FIXTURE"] else { return nil }
        guard !path.hasPrefix("/") else { return path }
        return Bundle.main.bundleURL.appending(path: path).path
    }
    #endif
}
