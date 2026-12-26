import AppKit
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// What the artist dropdown's searches ask for and show as letters arrive
/// (spec §2.3, the artist dropdown).
@MainActor
@Suite("People picker searches")
struct MacPeoplePickerSearchTests {
    /// The people both searches find for `name`: person 1 in the library and
    /// person 1 in the catalogs.
    private static func found(for name: String) -> FakePeopleState {
        var people = FakePeopleState()
        people.artistMatches = [name: [MacPeoplePickerFixture.person(1)]]
        people.catalogPeople = [
            name: .success(
                .answered(
                    people: [MacPeoplePickerFixture.catalogPerson(1)],
                    unreachable: nil
                )
            )
        ]
        return people
    }

    /// The arguments of each call named `name` that the picker made.
    private func calls(_ name: String, in line: OwedAnswers) -> [String] {
        line.calls.all.filter { $0.name == name }.map(\.arguments)
    }

    /// Focus the search field in `window`, with the insertion point after its
    /// text.
    private func editSearch(
        in window: NSWindow,
        of host: NSView
    ) throws -> NSTextView {
        let field = try #require(host.firstDescendant(ofType: NSTextField.self))
        #expect(window.makeFirstResponder(field))
        let editor = try #require(field.currentEditor() as? NSTextView)
        editor.moveToEndOfDocument(nil)
        return editor
    }

    /// Several of the letters arrive within one display frame, in which
    /// SwiftUI runs a view's `onChange` or `task(id:)` a few times and drops
    /// the later changes.
    @Test(
        "letters typed at once reach both searches, which find the whole name"
    )
    func eachLetterTypedAtOnceReachesBothSearches() async throws {
        let letters = "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz"
        let name = "Person" + letters
        let line = OwedAnswers()
        let clock = ManualClock()
        try await SnapshotTestSupport.withHostedWindow(
            MacPeoplePickerFixture.peoplePicker(
                over: FakeAppHandle(line: line, people: Self.found(for: name)),
                clock: clock
            ),
            size: MacPeoplePickerFixture.size,
            fake: line
        ) { window, host in
            try await clock.untilSleeps(begun: 2)
            let editor = try editSearch(in: window, of: host)
            for letter in letters {
                editor.insertText(
                    String(letter),
                    replacementRange: editor.selectedRange()
                )
                // The letter ends both pauses, and each search begins another.
                try await clock.untilSleeps(begun: clock.sleepsBegun + 2)
            }
            clock.advance(by: .milliseconds(500))
            try await Wait.untilSettled(window: window, fake: line) {
                try MacPeoplePickerFixture.top(of: "Person 1", in: window)
                    != nil
                    && MacPeoplePickerFixture.top(of: "Catalog 1", in: window)
                        != nil
            }
            #expect(calls("subscribeCatalogPeople", in: line) == [name])
            let listed = calls("people.subscribeListView", in: line)
            #expect(listed.count == 1, "\(listed)")
            #expect(listed.first?.contains(name) == true, "\(listed)")
        }
    }

    /// The pause has ended, and the search it held back has not yet run when
    /// the letter arrives.
    @Test(
        "a letter typed as the pause ends asks the catalogs for its name alone"
    )
    func aLetterTypedAsThePauseEndsAsksForItsNameAlone() async throws {
        let line = OwedAnswers()
        let clock = ManualClock()
        var people = Self.found(for: "Persona")
        // The library's search reads the earlier name and drops its answer.
        people.artistMatches["Person"] = []
        try await SnapshotTestSupport.withHostedWindow(
            MacPeoplePickerFixture.peoplePicker(
                over: FakeAppHandle(line: line, people: people),
                clock: clock
            ),
            size: MacPeoplePickerFixture.size,
            fake: line
        ) { window, host in
            try await clock.untilSleeps(begun: 2)
            let editor = try editSearch(in: window, of: host)
            clock.advance(by: .milliseconds(500))
            editor.insertText("a", replacementRange: editor.selectedRange())
            try await clock.untilSleeps(begun: 4)
            clock.advance(by: .milliseconds(500))
            try await Wait.untilSettled(window: window, fake: line) {
                try MacPeoplePickerFixture.top(of: "Person 1", in: window)
                    != nil
                    && MacPeoplePickerFixture.top(of: "Catalog 1", in: window)
                        != nil
            }
            #expect(
                calls("subscribeCatalogPeople", in: line) == ["Persona"]
            )
        }
    }
}
