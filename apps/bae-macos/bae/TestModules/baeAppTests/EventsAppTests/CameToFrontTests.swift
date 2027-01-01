import AppKit
import BaeKit
import FakeCore
import Testing

@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWelcomeTestSupport

/// Core hears each time the app becomes active, and then looks at once for the
/// computer that keeps the library.
@MainActor
@Suite("The app comes to the front", .serialized)
struct CameToFrontTests {
    private static let becameActive = Notification(
        name: NSApplication.didBecomeActiveNotification
    )

    @Test("With a library open, core hears that the app came to the front")
    func withALibraryOpen() async throws {
        try await FakeApp.with(albums: []) { app in
            let delegate = app.appDelegate()
            try await GridWindow.open(
                .landscape,
                hosting: .primaryWindow(delegate),
                on: app,
                minimumCardRows: 0
            ) { run in
                let before = run.calls("cameToFront").count
                delegate.applicationDidBecomeActive(Self.becameActive)
                try await run.settled()
                #expect(delegate.appService != nil)
                #expect(run.calls("cameToFront").count == before + 1)
            }
        }
    }

    @Test("In the welcome window, core hears that the app came to the front")
    func inTheWelcomeWindow() async throws {
        var launched: AppDelegate?
        try await WelcomeWindow.with(
            launch: { delegate in
                delegate.screen = .home
                launched = delegate
            },
            { welcome in
                let delegate = try #require(launched)
                let before = welcome.calls("cameToFront").count
                delegate.applicationDidBecomeActive(Self.becameActive)
                try await welcome.settle()
                #expect(delegate.appService == nil)
                #expect(welcome.calls("cameToFront").count == before + 1)
            }
        )
    }
}
