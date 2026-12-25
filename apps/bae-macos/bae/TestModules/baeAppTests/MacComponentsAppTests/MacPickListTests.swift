import AppKit
import BaeKit
import BaeKitServices
import BaeKitStore
import BaeKitViews
import FakeCore
import SwiftUI
import Testing

@testable import MacComponents
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppTestSupport
@testable import baeTestSupport

/// The pick list's found rows (spec §2.3 and §9.2, *Long lists*): they scroll
/// once they are taller than 280 points, a long search builds the rows near its
/// view, and a row that arrives above them leaves them where they were. The Add
/// row and Return add what the person typed.
@MainActor
@Suite("Pick list")
struct MacPickListTests {
    private static let size = NSSize(width: 360, height: 480)
    private static let rowHeight: CGFloat = 40
    /// The rows that fit in the 280 points the found rows draw before they
    /// scroll.
    private static let rowsInView = 7
    private static let add = "Add Mara as a new one"

    /// What the found rows drew.
    @MainActor
    final class Drawn {
        /// The rows built since the last clear, by number.
        var built: Set<Int> = []
        /// Where each row's top stands in the window.
        var tops: [Int: CGFloat] = [:]
    }

    private struct FoundRow: View {
        let number: Int
        let drawn: Drawn

        var body: some View {
            drawn.built.insert(number)
            return Text(verbatim: "Result \(number)")
                .frame(maxWidth: .infinity)
                .frame(height: MacPickListTests.rowHeight)
                .onGeometryChange(for: CGFloat.self) {
                    $0.frame(in: .global).minY
                } action: {
                    drawn.tops[number] = $0
                }
        }
    }

    private func pickList(
        _ rows: [Int],
        list: LoadEpoch? = nil,
        revision: UInt64 = 0,
        query: Binding<String> = .constant(""),
        add: String? = nil,
        onAdd: @escaping @MainActor () -> Void = {},
        drawn: Drawn
    ) -> some View {
        MacPickList(
            query: query,
            placeholder: "Find a thing, or type a new name",
            fieldLabel: "Thing",
            note: nil,
            add: add,
            onAdd: onAdd,
            foundList: { list },
            foundRevision: { revision }
        ) {
        } suggested: {
        } found: {
            ForEach(rows, id: \.self) { number in
                FoundRow(number: number, drawn: drawn)
                    .keptRow(id: number)
            }
        }
        .frame(
            width: Self.size.width,
            height: Self.size.height,
            alignment: .top
        )
    }

    /// The scroll view of the found rows.
    private func foundRows(in host: NSView) throws -> NSScrollView {
        try #require(host.firstDescendant(ofType: NSScrollView.self))
    }

    /// Scroll the found rows to `offset`.
    private func scroll(_ host: NSView, to offset: CGFloat) async throws {
        let scroll = try foundRows(in: host)
        scroll.contentView.scroll(to: NSPoint(x: 0, y: offset))
        scroll.reflectScrolledClipView(scroll.contentView)
        try await SnapshotTestSupport.settle(host)
    }

    @Test(
        "Found rows take their height up to 280 points",
        arguments: [
            FoundChange(from: 2, to: 200, before: 80, after: 280),
            FoundChange(from: 200, to: 1, before: 280, after: 40),
            FoundChange(from: 1, to: 0, before: 40, after: 0),
            FoundChange(from: 0, to: 3, before: 0, after: 120),
        ]
    )
    func foundRowsTakeTheirHeightUpTo280Points(_ change: FoundChange)
        async throws
    {
        let drawn = Drawn()
        try await SnapshotTestSupport.withHostedWindow(
            pickList(Array(0..<change.from), drawn: drawn),
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let found = try foundRows(in: host)
            #expect(found.frame.height == change.before)
            host.rootView.content = pickList(
                Array(0..<change.to),
                revision: 1,
                drawn: drawn
            )
            try await SnapshotTestSupport.settle(host)
            #expect(found.frame.height == change.after)
        }
    }

    @Test("A new search shows from its first row")
    func aNewSearchShowsFromItsFirstRow() async throws {
        let drawn = Drawn()
        // Each search opens a list of its own.
        let searches = [NSObject(), NSObject()]
        let lists = searches.map {
            LoadEpoch(instance: ObjectIdentifier($0))
        }
        try await SnapshotTestSupport.withHostedWindow(
            pickList(Array(0..<200), list: lists[0], drawn: drawn),
            size: Self.size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            let found = try foundRows(in: host)
            try HostedInput.sendScroll(
                CGSize(width: 0, height: 100),
                at: found.convert(
                    NSPoint(x: found.bounds.midX, y: found.bounds.midY),
                    to: nil
                ),
                in: window
            )
            try await Wait.untilLaidOut(host) {
                found.contentView.bounds.minY > 0
            }
            try await SnapshotTestSupport.settle(host)

            // The results of a new search replace the rows.
            host.rootView.content = pickList(
                Array(200..<400),
                list: lists[1],
                revision: 1,
                drawn: drawn
            )
            try await SnapshotTestSupport.settle(host)

            #expect(found.contentView.bounds.minY == 0)
        }
    }

    @Test("Return adds what the person typed")
    func returnAdds() async throws {
        let typed = Typed()
        let counter = ViewWorkCounter()
        try await withTypedPickList(typed, counter: counter) { window, host in
            let field = try await type("M", in: window, host)

            counter.startInteraction()
            try HostedInput.keyDown(.return, in: window)
            try await SnapshotTestSupport.settle(host)

            #expect(typed.added == ["M"])
            #expect(field.stringValue == "M")
            #expect(counter.work(of: "MacPickList") == nil)
        }
    }

    @Test("The Add row adds what the person typed")
    func theAddRowAdds() async throws {
        let typed = Typed()
        let counter = ViewWorkCounter()
        try await withTypedPickList(typed, counter: counter) { window, host in
            let field = try await type("M", in: window, host)
            let add = try #require(
                try AccessibilityTree.read(of: window, subject: "the list")
                    .nodes.first { $0.controlName == Self.add }
            )

            counter.startInteraction()
            try HostedInput.click(at: add.center(in: window), in: window)
            try await SnapshotTestSupport.settle(host)

            #expect(typed.added == ["M"])
            #expect(field.stringValue == "M")
            #expect(counter.work(of: "MacPickList") == nil)
        }
    }

    /// A pick list of two found rows that the person can type in and add
    /// from.
    private func withTypedPickList(
        _ typed: Typed,
        counter: ViewWorkCounter,
        _ body: (NSWindow, NSView) async throws -> Void
    ) async throws {
        try await SnapshotTestSupport.withHostedWindow(
            pickList(
                [0, 1],
                query: Bindable(typed).query,
                add: Self.add,
                onAdd: { typed.add() },
                drawn: Drawn()
            )
            .environment(\.viewWorkCounter, counter)
            .environment(BugReports.recording()),
            size: Self.size
        ) { window, host in
            try await SnapshotTestSupport.settle(host)
            try await body(window, host)
        }
    }

    /// Types `text` into the search field, and returns the field.
    private func type(_ text: String, in window: NSWindow, _ host: NSView)
        async throws -> NSTextField
    {
        let field = try #require(
            host.firstDescendant(ofType: NSTextField.self)
        )
        HostedInput.focus(field, in: window)
        try await SnapshotTestSupport.settle(host)
        try HostedInput.type(text, in: window)
        try await SnapshotTestSupport.settle(host)
        return field
    }

    @Test("a long result list builds only the rows near its view")
    func longResultListBuildsOnlyTheRowsNearView() async throws {
        let drawn = Drawn()
        try await SnapshotTestSupport.withHostedWindow(
            pickList(Array(0..<200), drawn: drawn),
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            let found = try #require(
                host.firstDescendant(ofType: NSScrollView.self)
            )
            #expect(found.frame.height == 280)
            var farthest = try #require(drawn.built.max())
            #expect(
                farthest <= Self.rowsInView * 2,
                "built row \(farthest) of 200"
            )
            drawn.built = []
            // Row 50 comes to the top.
            try await scroll(host, to: 50 * Self.rowHeight)
            #expect(drawn.built.contains(50))
            farthest = try #require(drawn.built.max())
            #expect(
                farthest <= 50 + Self.rowsInView * 2,
                "built row \(farthest) of 200"
            )
        }
    }

    @Test("a row added above keeps the rows in view still")
    func aRowAddedAboveKeepsTheRowsInViewStill() async throws {
        let drawn = Drawn()
        try await SnapshotTestSupport.withHostedWindow(
            pickList(Array(0..<200), drawn: drawn),
            size: Self.size
        ) { _, host in
            try await SnapshotTestSupport.settle(host)
            // Halfway down row 7, so row 8 is the first whole one.
            try await scroll(host, to: 7.5 * Self.rowHeight)
            let before = try #require(drawn.tops[8])
            // A row arrives above and the last one leaves, as when a list
            // that reads a window of its rows gets a new one.
            host.rootView.content = pickList(
                [200] + Array(0..<199),
                revision: 1,
                drawn: drawn
            )
            try await SnapshotTestSupport.settle(host)
            #expect(drawn.tops[8] == before)
        }
    }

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
            await clock.untilSleeps(begun: 2)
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
            try await self.scroll(host, to: 300)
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
}

/// A change of the number of found rows, and the height of the rows before
/// and after it.
struct FoundChange: Sendable {
    let from: Int
    let to: Int
    let before: CGFloat
    let after: CGFloat
}

/// What the person typed, and what each add found typed.
@MainActor
@Observable
private final class Typed {
    var query = ""
    var added: [String] = []

    /// Adds what is typed now.
    func add() {
        added.append(query)
    }
}
