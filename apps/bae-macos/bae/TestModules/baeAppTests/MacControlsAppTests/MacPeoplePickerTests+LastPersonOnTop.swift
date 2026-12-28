import AppKit
import BaeKit
import FakeCore
import Testing

@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The last of the library's people on top of the picker's rows, above the
/// catalogs' people, as the search's count and rows answer apart.
extension MacPeoplePickerTests {
    @Test("a count that answers first keeps the last person on top")
    func aCountThatAnswersFirstKeepsTheLastPersonOnTop() async throws {
        try await Self.withTheLastPersonOnTop(of: 6) { picker in
            let height = try picker.contentHeight
            // Person 0 leaves, and the count answers before the rows do.
            picker.line.hold(call: "PeopleListViewSubscription")
            picker.publish(Array(picker.found.dropFirst()), topRowMovedBy: -1)
            try await picker.settle()
            #expect(try picker.top(of: "Person 5") == picker.top)

            picker.line.release(call: "PeopleListViewSubscription")
            try await picker.settle()
            #expect(try picker.contentHeight < height)
            #expect(try picker.top(of: "Person 5") == picker.top)
        }
    }

    @Test("rows that answer first keep the last person on top")
    func rowsThatAnswerFirstKeepTheLastPersonOnTop() async throws {
        try await Self.withTheLastPersonOnTop(of: 3) { picker in
            let height = try picker.contentHeight
            // A person arrives first among the people found.
            picker.line.hold(call: "PeopleListCountSubscription")
            picker.publish(
                [MacPeoplePickerFixture.person(3)] + picker.found,
                topRowMovedBy: 1
            )
            try await picker.settle()
            #expect(try picker.contentHeight > height)
            #expect(try picker.top(of: "Person 2") == picker.top)

            picker.line.release(call: "PeopleListCountSubscription")
            try await picker.settle()
            #expect(try picker.top(of: "Person 2") == picker.top)
        }
    }

    @Test("a scroll before the count answers keeps the row scrolled to")
    func aScrollBeforeTheCountAnswersKeepsTheRowScrolledTo() async throws {
        try await Self.withTheLastPersonOnTop(of: 3) { picker in
            picker.line.hold(call: "PeopleListCountSubscription")
            picker.publish(
                [MacPeoplePickerFixture.person(3)] + picker.found,
                topRowMovedBy: 1
            )
            try await picker.settle()

            let offset = picker.scroll.contentView.bounds.origin.y
            try await picker.scroll.wheel(to: offset - picker.rowHeight)
            try await picker.settle()
            #expect(try picker.top(of: "Person 1") == picker.top)

            picker.line.release(call: "PeopleListCountSubscription")
            try await picker.settle()
            #expect(try picker.top(of: "Person 1") == picker.top)
        }
    }

    /// Runs `body` on the picker searching "Person", with the last of
    /// `library` of the library's people scrolled to the top of the found rows,
    /// above twelve of the catalogs'.
    private static func withTheLastPersonOnTop(
        of library: Int,
        _ body: (LastPersonOnTop) async throws -> Void
    ) async throws {
        let found = (0..<library).map(MacPeoplePickerFixture.person)
        var people = FakePeopleState()
        people.artistMatches = ["Person": found]
        people.catalogPeople = [
            "Person": .success(
                .answered(
                    people: (0..<12)
                        .map(MacPeoplePickerFixture.catalogPerson),
                    unreachable: nil,
                    discogsPage: nil
                )
            )
        ]
        let line = OwedAnswers()
        let handle = FakeAppHandle(line: line, people: people)
        let clock = ManualClock()
        try await SnapshotTestSupport.withHostedWindow(
            MacPeoplePickerFixture.peoplePicker(over: handle, clock: clock),
            size: MacPeoplePickerFixture.size,
            fake: line
        ) { window, host in
            try await clock.untilSleeps(begun: 2)
            clock.advance(by: .milliseconds(500))
            try await Wait.untilSettled(window: window, fake: line) {
                try MacPeoplePickerFixture.top(of: "Person 0", in: window)
                    != nil
            }
            let scroll = try #require(
                host.firstDescendant(ofType: NSScrollView.self)
            )
            let top = try #require(
                try MacPeoplePickerFixture.top(of: "Person 0", in: window)
            )
            let second = try #require(
                try MacPeoplePickerFixture.top(of: "Person 1", in: window)
            )
            let rowHeight = abs(second - top)
            try await scroll.wheel(to: rowHeight * CGFloat(library - 1))
            try await Wait.untilSettled(window: window, fake: line)
            let picker = LastPersonOnTop(
                window: window,
                scroll: scroll,
                line: line,
                handle: handle,
                found: found,
                top: top,
                rowHeight: rowHeight
            )
            #expect(try picker.top(of: "Person \(library - 1)") == top)
            try await body(picker)
        }
    }
}

/// The hosted picker with a person of the library on top of its found rows.
@MainActor
private struct LastPersonOnTop {
    let window: NSWindow
    let scroll: NSScrollView
    let line: OwedAnswers
    let handle: FakeAppHandle
    /// The library's people that the search found.
    let found: [BridgeArtistSearchResult]
    /// Where the found rows draw their top row.
    let top: CGFloat
    let rowHeight: CGFloat

    var contentHeight: CGFloat {
        get throws { try #require(scroll.documentView).frame.height }
    }

    func top(of name: String) throws -> CGFloat? {
        try MacPeoplePickerFixture.top(of: name, in: window)
    }

    func publish(
        _ matches: [BridgeArtistSearchResult],
        topRowMovedBy: Int64
    ) {
        handle.fakePeople.publishArtistMatches(
            matches,
            for: "Person",
            topRowMovedBy: topRowMovedBy
        )
    }

    func settle() async throws {
        try await Wait.untilSettled(window: window, fake: line)
    }
}
