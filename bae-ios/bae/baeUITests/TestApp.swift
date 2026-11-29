import XCTest

/// The state a UI test opens the app's library on, as bae-library's
/// `LibraryFixture` reads it. The app writes it straight into the library's
/// tables as it opens the library, before any of its services starts. A
/// phone's fixture holds albums only, whose tracks play nothing.
struct LibraryFixture: Encodable {
    /// One album, as the grid lists it.
    struct Album: Encodable {
        let title: String
        /// Who the album is credited to, in credit order.
        let artists: [String]
        let tracks: [String]
    }

    /// The library's albums in the order they were added, so the last is
    /// newest.
    var albums: [Album] = []
}

extension XCTestCase {
    /// Launch the app on a library of its own, in a fresh temporary bae
    /// directory with its keys in an in-memory keychain, holding the state
    /// `library` names, and return once the library screen shows.
    @MainActor
    func launchApp(library: LibraryFixture = LibraryFixture()) throws -> XCUIApplication {
        let root = FileManager.default.temporaryDirectory
            .appendingPathComponent(UUID().uuidString, isDirectory: true)
        try FileManager.default.createDirectory(
            at: root,
            withIntermediateDirectories: true
        )
        addTeardownBlock {
            try FileManager.default.removeItem(at: root)
        }

        let app = XCUIApplication()
        app.launchEnvironment["BAE_UI_TESTING"] = "1"
        app.launchEnvironment["BAE_UI_TESTING_CREATE_LIBRARY"] = "1"
        // The app's log, at every level, which the test attaches and, when it
        // failed, prints into the job log.
        let appLog = root.appendingPathComponent("app.log")
        app.launchEnvironment["BAE_UI_TESTING_LOG"] = appLog.path
        if !library.albums.isEmpty {
            let fixture = root.appendingPathComponent("library.json")
            try JSONEncoder().encode(library).write(to: fixture)
            app.launchEnvironment["BAE_UI_TESTING_LIBRARY_FIXTURE"] = fixture.path
        }
        app.launch()
        addTeardownBlock { app.terminate() }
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
                let shown = String(app.debugDescription.prefix(60_000))
                print(
                    "---- accessibility tree of \(name) ----\n\(shown)\n---- end ----"
                )
            }
        }
        // The library screen's bar shows More once the library is open.
        guard app.buttons["More"].waitForExistence(timeout: 30) else {
            throw LibraryDidNotOpen()
        }
        return app
    }
}

extension XCUIElementQuery {
    /// The element whose name starts with `words`, such as a row that reads
    /// its title then its subtitle.
    func starting(with words: String) -> XCUIElement {
        matching(NSPredicate(format: "label BEGINSWITH %@", words)).firstMatch
    }

    /// The element whose name holds `words`, such as a track's row, which
    /// reads its number, its title and its length.
    func containing(_ words: String) -> XCUIElement {
        matching(NSPredicate(format: "label CONTAINS %@", words)).firstMatch
    }
}

/// The launched app never showed its library.
private struct LibraryDidNotOpen: Error {}
