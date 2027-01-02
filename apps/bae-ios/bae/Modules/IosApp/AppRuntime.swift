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

    /// Hides the iPhone app on a Mac for a UI test's launch, which the hosted
    /// tests' support shows again once its window is on the display builds
    /// leased to the run: AppKit opens the window wherever its saved frame
    /// puts it, and a hidden app's windows are on no display while AppKit
    /// orders them in. AppKit shows the app again as it finishes launching,
    /// so the app hides again at both of its launch notifications. The iOS
    /// SDK declares no AppKit, so this reaches NSApplication through the
    /// Objective-C runtime.
    @MainActor
    public static func hideOnMacForUITesting(environment: [String: String]) {
        guard isUITesting(environment: environment), ProcessInfo.processInfo.isiOSAppOnMac else {
            return
        }
        guard let type = NSClassFromString("NSApplication"),
            let application = (type as AnyObject).value(forKey: "sharedApplication") as? NSObject
        else {
            preconditionFailure("the iPhone app on a Mac runs in AppKit's application")
        }
        let hide: @MainActor @Sendable () -> Void = {
            application.perform(NSSelectorFromString("hide:"), with: nil)
        }
        hide()
        for name in [
            "NSApplicationWillFinishLaunchingNotification",
            "NSApplicationDidFinishLaunchingNotification",
        ] {
            NotificationCenter.default.addObserver(
                forName: Notification.Name(name),
                object: nil,
                queue: nil
            ) { _ in
                // AppKit posts both on the main thread, and with no queue the
                // observer runs there during the post.
                MainActor.assumeIsolated { hide() }
            }
        }
    }

    /// The test bundle supplies the screens and library for this launch.
    public static func hostsFakeInteractions(environment: [String: String]) -> Bool {
        environment["BAE_HOSTED_FAKE_INTERACTIONS"] == "1"
    }

    /// The launch creates a library when the device has none.
    public static func createsLibraryForUITesting(
        environment: [String: String]
    ) -> Bool {
        environment["BAE_UI_TESTING_CREATE_LIBRARY"] == "1"
    }

    /// The JSON file naming the state a UI test opens the app on, which
    /// bae-app-base's `LibraryFixture` reads. A relative path names a file
    /// in the app's bundle, which a sandboxed app can read: the smoke
    /// tests' bundle, which the app's bundle holds, carries its own fixture
    /// (apps/bae-ios/bae/BUILD.bazel).
    public static func libraryFixtureForUITesting(
        environment: [String: String]
    ) -> String? {
        guard let path = environment["BAE_UI_TESTING_LIBRARY_FIXTURE"] else { return nil }
        guard !path.hasPrefix("/") else { return path }
        return Bundle.main.bundleURL.appending(path: path).path
    }
    #endif
}
