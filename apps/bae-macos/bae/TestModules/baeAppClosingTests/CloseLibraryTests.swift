import AppKit
import Testing

@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// File ▸ Close Library closes the library the window shows, and the test
/// opens it again after. It runs in a bae of its own: the other tests share
/// the one library this closes.
@MainActor
@Suite("Close Library")
struct CloseLibraryTests {
    @Test("The Close Library command returns to the welcome chooser")
    func closeLibraryCommandReturnsToTheWelcomeChooser() async throws {
        try await GridWindow.open(.landscape) { run in
            try await run.withKeyFocus {
                let titles = try #require(NSApp.mainMenu).items.map(\.title)
                let file = try #require(titles.firstIndex(of: "File"))
                let edit = try #require(titles.firstIndex(of: "Edit"))
                #expect(file < edit)
                #expect(
                    try run.enabled(["Close Library"], in: "File")
                        == ["Close Library": true]
                )

                try await run.reopeningTheLibrary {
                    try run.choose("Close Library", in: "File")

                    try await run.settled(
                        "the welcome chooser to show",
                        within: 15
                    ) {
                        try run.lists("Your music, everywhere")
                    }
                    try await run.settled(
                        "the window to take the chooser's width"
                    ) {
                        abs(run.window.frame.width - 690) <= 2
                    }
                }
            }
        }
    }
}
