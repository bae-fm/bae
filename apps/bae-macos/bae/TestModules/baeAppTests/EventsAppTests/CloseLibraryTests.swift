import AppKit
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// File ▸ Close Library closes the fake session shown in the primary window.
@MainActor
@Suite("Close Library")
struct CloseLibraryTests {
    @Test("The Close Library command returns to the welcome chooser")
    func closeLibraryCommandReturnsToTheWelcomeChooser() async throws {
        try await FakeApp.with(albums: []) { app in
            let delegate = app.appDelegate()
            try await GridWindow.open(
                .landscape,
                hosting: .primaryWindow(delegate),
                on: app,
                minimumCardRows: 0
            ) { run in
                try await run.withKeyFocus {
                    let titles = try #require(NSApp.mainMenu).items.map(\.title)
                    let file = try #require(titles.firstIndex(of: "File"))
                    let edit = try #require(titles.firstIndex(of: "Edit"))
                    #expect(file < edit)
                    #expect(
                        try run.enabled(["Close Library"], in: "File")
                            == ["Close Library": true]
                    )

                    try run.choose("Close Library", in: "File")
                    try await Wait.untilSettled(
                        "the welcome chooser to show at its width",
                        window: run.window,
                        fake: app.line,
                        {
                            try run.lists("Your music, everywhere")
                                && abs(run.window.frame.width - 690) <= 2
                        },
                        libraryChange: { delegate.libraryChange }
                    )
                    #expect(run.calls("closeLibrary") == [""])
                }
            }
        }
    }
}
