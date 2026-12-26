import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The artist dropdown's found people (spec §9.2, *Long lists*): people who
/// arrive or leave above the rows in view leave those rows where they were.
@MainActor
@Suite("People picker")
struct MacPeoplePickerTests {
    private static let size = NSSize(width: 360, height: 480)

    private static func person(_ number: Int) -> BridgeArtistSearchResult {
        BridgeArtistSearchResult(
            artist: BridgeExistingPerson(
                personId: "person-\(number)",
                name: "Person \(number)",
                sortName: nil,
                musicbrainzArtistId: nil,
                discogsArtistId: nil
            ),
            image: nil,
            matchedOtherName: nil,
            says: nil
        )
    }

    private static func catalogPerson(_ number: Int) -> BridgeCatalogPerson {
        BridgeCatalogPerson(
            found: BridgeCatalogArtistMatch(
                recordId: "record-\(number)",
                name: "Catalog \(number)",
                says: .discogs(thumbnail: nil)
            ),
            credit: BridgeArtistCredit(
                name: "Catalog \(number)",
                sortName: nil,
                musicbrainzArtistId: nil,
                discogsArtistId: "record-\(number)",
                creditedAs: nil
            )
        )
    }

    /// The top of the row named `name` in the window, or nil while no row
    /// has that name.
    private func top(of name: String, in window: NSWindow) throws -> CGFloat? {
        try AccessibilityTree.read(of: window, subject: "the picker").nodes
            .first { $0.controlName == name }
            .map { $0.center(in: window).y }
    }

    /// The artist picker over `handle`, with "Person" typed.
    private func peoplePicker(
        over handle: FakeAppHandle,
        clock: ManualClock
    ) -> some View {
        let library = Library(
            handle: handle,
            unanswered: nil,
            bugReporter: RecordingBugReporter()
        )
        return MacPeoplePicker(
            field: nil,
            artistSearch: library.artistSearch,
            query: "Person",
            onChange: { _ in },
            onClose: {}
        )
        .environment(\.debounceClock, DebounceClock(clock))
        .environment(PersonSources(handle: handle, unanswered: nil))
        .environment(ImageStore(fetchLibraryImageBytes: { _, _ in nil }))
        .frame(
            width: Self.size.width,
            height: Self.size.height,
            alignment: .top
        )
    }

    /// Several of the letters arrive within one display frame, in which
    /// SwiftUI runs a view's `onChange` or `task(id:)` a few times and drops
    /// the later changes.
    @Test("each of many letters typed at once reaches both searches")
    func eachLetterTypedAtOnceReachesBothSearches() async throws {
        let line = OwedAnswers()
        let clock = ManualClock()
        try await SnapshotTestSupport.withHostedWindow(
            peoplePicker(
                over: FakeAppHandle(line: line, people: FakePeopleState()),
                clock: clock
            ),
            size: Self.size,
            fake: line
        ) { window, host in
            try await clock.untilSleeps(begun: 2)
            let field = try #require(
                host.firstDescendant(ofType: NSTextField.self)
            )
            #expect(window.makeFirstResponder(field))
            let editor = try #require(field.currentEditor() as? NSTextView)
            editor.moveToEndOfDocument(nil)
            for letter in "abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxyz"
            {
                editor.insertText(
                    String(letter),
                    replacementRange: editor.selectedRange()
                )
                // The letter ends both pauses, and each search begins another.
                try await clock.untilSleeps(begun: clock.sleepsBegun + 2)
            }
            #expect(clock.sleepsWaiting == 2)
        }
    }

    @Test("a person who arrives above the picker's rows leaves them still")
    func aPersonWhoArrivesAboveLeavesThePickersRowsStill() async throws {
        let found = (0..<200).map(Self.person)
        var people = FakePeopleState()
        people.artistMatches = ["Person": found]
        people.catalogPeople = ["Person": .success(.searching)]
        let line = OwedAnswers()
        let handle = FakeAppHandle(line: line, people: people)
        let clock = ManualClock()
        try await SnapshotTestSupport.withHostedWindow(
            peoplePicker(over: handle, clock: clock),
            size: Self.size,
            fake: line
        ) { window, host in
            // The search's pause and the catalogs', whose answer is the
            // loading row.
            try await clock.untilSleeps(begun: 2)
            clock.advance(by: .milliseconds(500))
            try await Wait.untilSettled(window: window, fake: line) {
                try top(of: "Person 0", in: window) != nil
            }
            let scroll = try #require(
                host.firstDescendant(ofType: NSScrollView.self)
            )
            // The library's people arrived above the catalogs' loading row,
            // and the list still shows the first of them.
            #expect(scroll.contentView.bounds.origin.y == 0)
            #expect(try top(of: "Person 199", in: window) == nil)
            try await scroll.scroll(to: 300, settling: host)
            try await Wait.untilSettled(window: window, fake: line)
            let before = try #require(try top(of: "Person 8", in: window))
            let height = try #require(scroll.documentView).frame.height
            handle.fakePeople.publishArtistMatches(
                [Self.person(200)] + found,
                for: "Person"
            )
            try await Wait.untilSettled(window: window, fake: line)
            #expect(try #require(scroll.documentView).frame.height > height)
            #expect(try top(of: "Person 8", in: window) == before)
        }
    }

    @Test("at the picker's end, rows that answer before their count stay")
    func rowsThatAnswerFirstKeepTheLastPersonOnTop() async throws {
        let found = (0..<200).map(Self.person)
        var people = FakePeopleState()
        people.artistMatches = ["Person": found]
        people.catalogPeople = [
            "Person": .success(.answered(people: [], unreachable: nil))
        ]
        let line = OwedAnswers()
        let handle = FakeAppHandle(line: line, people: people)
        let clock = ManualClock()
        try await SnapshotTestSupport.withHostedWindow(
            peoplePicker(over: handle, clock: clock),
            size: Self.size,
            fake: line
        ) { window, host in
            try await clock.untilSleeps(begun: 2)
            clock.advance(by: .milliseconds(500))
            try await Wait.untilSettled(window: window, fake: line) {
                try top(of: "Person 0", in: window) != nil
            }
            let scroll = try #require(
                host.firstDescendant(ofType: NSScrollView.self)
            )
            let document = try #require(scroll.documentView)
            try await scroll.wheel(
                to: document.frame.height - scroll.contentView.bounds.height
            )
            try await Wait.untilSettled(window: window, fake: line)
            let before = try #require(try top(of: "Person 199", in: window))
            // The rows' answer arrives, and the count's doesn't.
            line.hold(call: "PeopleListCountSubscription")
            handle.fakePeople.publishArtistMatches(
                [Self.person(200)] + found,
                for: "Person"
            )
            try await Wait.untilSettled(window: window, fake: line)
            #expect(try top(of: "Person 199", in: window) == before)
            line.release(call: "PeopleListCountSubscription")
            try await Wait.untilSettled(window: window, fake: line)
            #expect(try top(of: "Person 199", in: window) == before)
        }
    }

    @Test("a catalog's person who leaves above leaves the picker's rows still")
    func aCatalogsPersonWhoLeavesAboveLeavesThePickersRowsStill() async throws {
        var cataloged = (0..<200).map(Self.catalogPerson)
        var people = FakePeopleState()
        people.artistMatches = ["Person": (0..<2).map(Self.person)]
        people.catalogPeople = [
            "Person": .success(
                .answered(people: cataloged, unreachable: nil)
            )
        ]
        let line = OwedAnswers()
        let handle = FakeAppHandle(line: line, people: people)
        let clock = ManualClock()
        try await SnapshotTestSupport.withHostedWindow(
            peoplePicker(over: handle, clock: clock),
            size: Self.size,
            fake: line
        ) { window, host in
            try await clock.untilSleeps(begun: 2)
            clock.advance(by: .milliseconds(500))
            try await Wait.untilSettled(window: window, fake: line) {
                try top(of: "Catalog 0", in: window) != nil
            }
            let scroll = try #require(
                host.firstDescendant(ofType: NSScrollView.self)
            )
            // Past the library's two people, so a catalog's person is on top.
            try await scroll.scroll(to: 300, settling: host)
            try await Wait.untilSettled(window: window, fake: line)
            let before = try #require(try top(of: "Catalog 8", in: window))
            let height = try #require(scroll.documentView).frame.height
            cataloged.remove(at: 1)
            handle.fakePeople.publishCatalogPeople(
                .success(.answered(people: cataloged, unreachable: nil)),
                for: "Person"
            )
            try await Wait.untilSettled(window: window, fake: line)
            #expect(try #require(scroll.documentView).frame.height < height)
            #expect(try top(of: "Catalog 8", in: window) == before)
        }
    }
}
