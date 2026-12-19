import AppKit
import BaeKit
import Testing

@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport

/// Edit ▸ Cut, Copy and Paste in the running app act on the focused text, and
/// are enabled only when it can do what they say.
@MainActor
@Suite("The Edit menu's clipboard items")
struct EditMenuClipboardTests {
    @Test("The clipboard items follow what the focused text can do")
    func clipboardItemsFollowWhatTheFocusedTextCanDo() async throws {
        try await GridWindow.open(.landscape) { run in
            // Nothing on the clipboard, so nothing can be pasted.
            NSPasteboard.general.clearContents()

            // The search field, with text in it and none of it selected.
            try await run.withKeyFocus {
                try await run.search(for: "Album")
                #expect(
                    try run.enabled(["Cut", "Copy", "Paste"], in: "Edit")
                        == ["Cut": false, "Copy": false, "Paste": false]
                )

                try run.key(.a, modifiers: .command)
                #expect(
                    try run.enabled(["Cut", "Copy", "Paste"], in: "Edit")
                        == ["Cut": true, "Copy": true, "Paste": false]
                )

                try run.choose("Copy", in: "Edit")
                try await run.settled("the pasteboard to hold the copied text")
                {
                    NSPasteboard.general.string(forType: .string) == "Album"
                }
                #expect(
                    try run.enabled(["Paste"], in: "Edit") == ["Paste": true]
                )
            }
        }
    }

    /// The Edit menu read between keystrokes in the search field, after each
    /// keystroke's results arrive, offers Select All for the field's text and
    /// Copy once some is selected; chosen, they select and copy all of it.
    @Test("The search field's text copies while its results arrive")
    func searchFieldsTextCopiesWhileResultsArrive() async throws {
        let query = "Album 0"
        let answer = try #require(SearchFixture.responses[query])
        // The search trims the text, so "Album " searches for "Album" again.
        let typed = (1...query.count)
            .map {
                String(query.prefix($0)).trimmingCharacters(in: .whitespaces)
            }
        let results = Dictionary(
            typed.map { ($0, answer) },
            uniquingKeysWith: { first, _ in first }
        )
        try await SearchFixture.open(results: results) { run, _, clock in
            NSPasteboard.general.clearContents()
            try await run.withKeyFocus {
                try await run.focusSearchField()
                var searched = ""
                var debounces = 0
                for (letter, text) in zip(query, typed) {
                    try run.type(String(letter))
                    if text != searched {
                        searched = text
                        debounces += 1
                        await clock.untilSleeps(begun: debounces)
                        try await run.settled("the search subscription to open")
                        clock.advance(by: .milliseconds(300))
                        try await run.settled("the results for \(text) to show")
                        {
                            run.target.uiStore.searchResults?.query == text
                        }
                    }
                    #expect(
                        try run.enabled(["Copy", "Select All"], in: "Edit")
                            == ["Copy": false, "Select All": true],
                        "after \(letter)"
                    )
                }

                try run.choose("Select All", in: "Edit")
                try run.choose("Copy", in: "Edit")
                try await run.settled("the pasteboard to hold the copied text")
                {
                    NSPasteboard.general.string(forType: .string) == query
                }
            }
        }
    }
}
