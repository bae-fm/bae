import AppKit
import XCTest

extension XCTestCase {
    /// Launches `app` and brings it to the front.
    @MainActor
    static func start(_ app: XCUIApplication) {
        app.launch()
        app.activate()
    }

    /// Ends the processes `launched` at once, and no other bae of the
    /// machine. The test's library is thrown away with its home folder, so
    /// the app needs no quit, which closes the library and takes seconds.
    @MainActor
    static func end(_ launched: [NSRunningApplication]) {
        for process in launched { process.forceTerminate() }
    }

    /// The baes of the UI tests that the OS runs now.
    static func runningBaes() -> [NSRunningApplication] {
        NSRunningApplication.runningApplications(
            withBundleIdentifier: "fm.bae.desktop.uitests"
        )
    }

    /// Launch the app on an empty library of its own, under a fresh `HOME`,
    /// and return once the library is open.
    @MainActor
    func launchApp() throws -> XCUIApplication {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        let home = root.appendingPathComponent("home", isDirectory: true)
        try FileManager.default.createDirectory(
            at: home,
            withIntermediateDirectories: true
        )
        addTeardownBlock { try FileManager.default.removeItem(at: root) }

        let app = XCUIApplication()
        app.launchEnvironment["HOME"] = home.path
        app.launchEnvironment["BAE_UI_TESTING"] = "1"
        app.launchEnvironment["BAE_UI_TESTING_CREATE_LIBRARY"] = "1"
        // The display builds leased to the run, which the app opens each of
        // its windows on.
        guard
            let display = ProcessInfo.processInfo.environment["BUILDS_DISPLAY"]
        else {
            throw NoLeasedDisplay()
        }
        app.launchEnvironment["BAE_UI_TESTING_DISPLAY"] = display
        // The app's log, at every level, which the test attaches and, when it
        // failed, prints into the job log.
        let appLog = root.appendingPathComponent("app.log")
        app.launchEnvironment["BAE_UI_TESTING_LOG"] = appLog.path
        let before = Set(Self.runningBaes().map(\.processIdentifier))
        Self.start(app)
        // The process this launch started: the baes that run now and did not
        // before.
        let launched = Self.runningBaes()
            .filter { !before.contains($0.processIdentifier) }
        addTeardownBlock { Self.end(launched) }
        // XCTest runs teardown blocks in reverse order, so this block runs
        // before the one that ends the app, while the app is still running.
        addTeardownBlock { [self, app] in
            let text = try String(contentsOf: appLog, encoding: .utf8)
            let attachment = XCTAttachment(string: text)
            attachment.name = "app.log"
            attachment.lifetime = .keepAlways
            add(attachment)
            if (testRun?.totalFailureCount ?? 0) > 0 {
                print("---- app log of \(name) ----\n\(text)---- end ----")
                // What the app showed when the test failed, cut to what a
                // job log can hold.
                let shown = String(app.debugDescription.prefix(60_000))
                print(
                    "---- accessibility tree of \(name) ----\n\(shown)\n---- end ----"
                )
            }
        }
        // The window says "Loading…" until the library opens, and only then
        // shows the title bar's Library section.
        guard
            app.windows.firstMatch.sectionTab("Library")
                .appears()
        else {
            throw LibraryDidNotOpen()
        }
        return app
    }
}

/// The launched app never showed its library.
private struct LibraryDidNotOpen: Error {}

/// The runner has no leased display for the app's windows.
private struct NoLeasedDisplay: Error, CustomStringConvertible {
    var description: String {
        "BUILDS_DISPLAY names no display: builds-next names the display it leases to a test action that asks for one"
    }
}
