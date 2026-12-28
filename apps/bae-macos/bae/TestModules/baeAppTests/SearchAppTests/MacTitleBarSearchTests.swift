import AppKit
import BaeKit
import FakeCore
import SwiftUI
import Testing

@testable import BaeKitServices
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppTestSupport
@testable import baeTestSupport

/// Spec, §2.1: the title bar's search field searches for the text it shows.
@MainActor
@Suite("The title bar's search field")
struct MacTitleBarSearchTests {
    private struct Bar: View {
        @State
        private var search = TitleBarSearch()

        var body: some View {
            MacTitleBar(
                search: search,
                measurements: TitleBarMeasurements()
            )
        }
    }

    /// SwiftUI runs a view's `onChange` a few times in one display frame and
    /// drops the later changes.
    @Test("Letters typed at once reach the search, which reads the whole text")
    func eachLetterTypedAtOnceReachesTheSearch() async throws {
        let query = "Album" + HostedInput.lettersTypedAtOnce
        let line = OwedAnswers()
        let handle = FakeAppHandle(line: line, searchResults: [query: .fake()])
        let clock = ManualClock()
        let projections = LibraryProjectionStore(
            library: Library(librarySearch: {
                LibrarySearch(
                    handle.search().subscribeLibrarySearch(),
                    unanswered: line.unanswered
                )
            }),
            bugReporter: BugReports.recording(),
            clock: clock
        )
        try await AppHostedWindow.with(
            Bar().environment(projections),
            in: .mainWindow,
            size: NSSize(
                width: MainWindow.minSize.width,
                height: MacTitleBar.height
            )
        ) { window, host in
            let field = try #require(
                host.firstDescendant(ofType: NSTextField.self)
            )
            #expect(window.makeFirstResponder(field))
            let editor = try #require(field.currentEditor() as? NSTextView)
            try await HostedInput.insertEachLetter(query, into: editor) {
                typed in
                // Each letter ends the pause and begins another.
                try await clock.untilSleeps(begun: typed.count)
            }
            clock.advance(by: .milliseconds(300))
            try await Wait.until {
                line.calls.all.contains(
                    RecordedCall("librarySearch.setQuery", query)
                )
            }
        }
    }
}
