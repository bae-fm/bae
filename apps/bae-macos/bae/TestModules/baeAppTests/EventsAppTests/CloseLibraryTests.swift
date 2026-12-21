import AppKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeWorkBudgets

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

                    let before = app.line.calls.all.count
                    let over = try await run.overBudget(.closeLibrary) {
                        try run.choose("Close Library", in: "File")
                        try await Wait.untilSettled(
                            "the welcome window to resize",
                            window: run.window,
                            fake: app.line,
                            { abs(run.window.frame.width - 690) <= 2 },
                            libraryChange: { delegate.libraryChange }
                        )
                    }
                    #expect(over.isEmpty, "\(over.joined(separator: "\n"))")

                    let calls = app.line.calls.all.dropFirst(before)
                    #expect(
                        Array(calls.prefix(2))
                            == [
                                RecordedCall("previewStop"),
                                RecordedCall("closeLibrary"),
                            ]
                    )
                    // The chooser reads its listings and unfinished work concurrently.
                    #expect(
                        calls.dropFirst(2).map(\.description).sorted()
                            == [
                                "listLibraries", "savedRestoreCodes",
                                "unfinishedJoins", "unfinishedRestores",
                            ]
                    )
                    let showsWelcome = try run.lists("Your music, everywhere")
                    #expect(showsWelcome)
                }
            }
        }
    }
}
