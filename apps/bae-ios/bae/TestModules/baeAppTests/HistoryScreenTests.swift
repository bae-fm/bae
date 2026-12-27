import BaeKit
import BaeKitViews
import FakeCore
import XCTest

@testable import baeAppTestSupport

/// History, which the person's menu opens, over a fake core that gives the
/// library the plays of `HistoryFixture`.
///
/// Spec, §5.3, *History*: the screen lists the plays this device holds,
/// newest first, under the day they were played, and shows everyone's plays
/// or one person's; §11.6: each view's work in an interaction stays within
/// its budget.
final class HistoryScreenTests: HostedTestCase {
    private static let album = "Twelve Discs, Wilder Fenn"

    @MainActor
    private func library(_ history: FakeHistory) async throws -> (HostedScreen, FakeLibrary) {
        let library = FakeLibrary(history: history, people: .fakeAlone(HistoryFixture.ana))
        let screen = try await HostedScreen.fakeLibrary(library, showing: Self.album, for: self)
        try await screen.tap(.button("Your menu"))
        return (screen, library)
    }

    /// History by its route, so that the case opens no menu to reach it,
    /// once it shows `query`.
    @MainActor
    private func history(
        _ history: FakeHistory,
        showing query: HostedQuery,
        dayClock: DayClock? = nil
    ) async throws -> (HostedScreen, FakeLibrary) {
        let library = FakeLibrary(history: history, people: .fakeAlone(HistoryFixture.ana))
        let screen = try await HostedScreen.fakeLibrary(
            library,
            opening: .history,
            showing: query,
            dayClock: dayClock,
            for: self
        )
        return (screen, library)
    }

    @MainActor
    func testChoosingHistoryInThePersonsMenuListsThePlaysUnderTheirDays() async throws {
        let (screen, library) = try await library(HistoryFixture.withPlays)
        try await openHistory(screen, counting: .history(.open))
        for title in ["Track 3-02", "Track 1-01", "Track 2-03"] {
            XCTAssertNotNil(screen.find(.button(containing: title)), title)
        }
        for day in [HistoryFixture.newerDay, HistoryFixture.olderDay] {
            XCTAssertNotNil(screen.find(.any(containing: HistoryWords.day(day))))
        }
        XCTAssertEqual(
            library.line.calls.all.map(\.name).filter { $0 == "listView.history" },
            ["listView.history"]
        )
    }

    @MainActor
    func testTheDayHeadingsChangeAsTheCalendarDayChanges() async throws {
        let dayClock = ManualDayClock(noonOf: HistoryFixture.newerDay)
        let (screen, _) = try await history(
            HistoryFixture.withPlays,
            showing: .button(containing: "Track 3-02"),
            dayClock: dayClock.clock
        )
        XCTAssertNotNil(screen.find(.text("Today")))
        XCTAssertNotNil(screen.find(.text("Yesterday")))

        let over = try await screen.performing(
            .history(.changeDay),
            settling: "History to word its days again"
        ) {
            dayClock.passMidnight()
        }

        XCTAssertNil(screen.find(.text("Today")))
        XCTAssertNotNil(screen.find(.text("Yesterday")))
        let older = HistoryWords.day(HistoryFixture.olderDay, now: dayClock.now)
        XCTAssertNotNil(screen.find(.text(older)), older)
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }

    @MainActor
    func testChoosingHistoryWithNoPlaysSaysNoPlaysYet() async throws {
        let (screen, library) = try await library(HistoryFixture.withoutPlays)
        try await openHistory(screen, counting: .history(.openEmpty))
        XCTAssertNotNil(screen.find(.text("No plays yet")))
        XCTAssertEqual(
            library.calls(startingWith: "listView.history"),
            [RecordedCall("listView.history", "everyone")]
        )
    }

    @MainActor
    private func openHistory(_ screen: HostedScreen, counting interaction: Interaction) async throws
    {
        let over = try await screen.performing(interaction, settling: "History to open") {
            try await screen.tap(.button("History"))
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        XCTAssertNotNil(screen.find(.button("Everyone")))
    }

    @MainActor
    func testChoosingAPersonListsTheirPlaysAlone() async throws {
        let (screen, library) = try await history(
            HistoryFixture.withPlays,
            showing: .button(containing: "Track 3-02")
        )
        try await screen.tap(.button("Everyone"))
        for person in HistoryFixture.people {
            _ = try await screen.element(.button(person.name))
        }
        let over = try await screen.counting("choosing Ben in History's menu") {
            try await screen.tap(.button("Ben"))
            try await screen.untilSettled("History to list Ben's plays alone") {
                screen.find(.button("Ben")) != nil
                    && screen.find(.button(containing: "Track 1-01")) == nil
            }
            return WorkBudgets.overBudget(.history(.showAPersonsPlays), counter: screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        _ = try await screen.element(.button(containing: "Track 2-03"))
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "listView.history" }.map(\.arguments),
            ["everyone", HistoryFixture.ben.member]
        )
    }

    @MainActor
    func testChoosingAPersonWithNoPlaysSaysNoPlaysFromThem() async throws {
        let person = FakeHistory.person("Adelina Rosamund Maplewick Theodora Silverbrook")
        let history = FakeHistory(
            plays: HistoryFixture.plays,
            people: HistoryFixture.people + [person]
        )
        let (screen, library) = try await self.history(
            history,
            showing: .button(containing: "Track 3-02")
        )
        let backBefore = try await screen.element(.button("Albums")).frame

        try await screen.tap(.button("Everyone"))
        let over = try await screen.counting("choosing \(person.name) in History's menu") {
            try await screen.tap(.button(person.name))
            try await screen.untilSettled("History to say \(person.name) has no plays") {
                screen.find(.text("No plays from \(person.name)")) != nil
            }
            return WorkBudgets.overBudget(.history(.showAPersonWithNoPlays), counter: screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))

        let backAfter = try XCTUnwrap(screen.find(.button("Albums"))).frame
        let filter = try XCTUnwrap(screen.find(.button(person.name))).frame
        XCTAssertEqual(backAfter.width, backBefore.width, accuracy: 0.5)
        XCTAssertLessThanOrEqual(backAfter.maxX, filter.minX)
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "listView.history" }.map(\.arguments),
            ["everyone", person.member]
        )
    }

    @MainActor
    func testATapOnAPlayOpensItsAlbum() async throws {
        let (screen, library) = try await history(
            HistoryFixture.withPlays,
            showing: .button(containing: "Track 2-03")
        )
        let row = try await screen.element(.button(containing: "Track 2-03"))
        let over = try await screen.counting("opening a play's album") {
            try await screen.activate(row)
            try await screen.untilSettled("the album to list its tracks") {
                screen.work.work(of: "AlbumTrackRow") != nil
            }
            return WorkBudgets.overBudget(.history(.openPlayedAlbum), counter: screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        _ = try await screen.element(.button(starting: "3, Track 2-03"))
        XCTAssertEqual(
            library.line.calls.all.map(\.name).filter { $0 == "albumHead.setId" },
            ["albumHead.setId"]
        )
    }
}

/// What stays on screen as plays arrive, and as another choice of whose
/// plays replaces the list, under a scrolled History.
extension HistoryScreenTests {
    @MainActor
    func testAPlayThatArrivesAboveLeavesTheTopRowInPlace() async throws {
        let (screen, library) = try await history(
            FakeHistory(plays: HistoryFixture.manyPlays, people: HistoryFixture.people),
            showing: .button(containing: "Track 1-01")
        )
        try await screen.scroll(600)
        try await screen.untilSettled("History to scroll")
        let before = try await screen.element(.button(containing: "Track 1-14")).frame

        let over = try await screen.performing(
            .history(.playArrivesAbove),
            settling: "History to take the new play"
        ) {
            library.handle.publishHistory(
                [HistoryFixture.laterPlay] + HistoryFixture.manyPlays
            )
        }

        let after = try XCTUnwrap(screen.find(.button(containing: "Track 1-14"))).frame
        XCTAssertEqual(after.minY, before.minY, accuracy: 0.5)
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        // The new play is above the screen.
        try await screen.scroll(-700, step: -8)
        _ = try await screen.element(.button(containing: "Track 4-01"))
    }

    /// The play on top is then too far up for History to build its row at the
    /// offset it had.
    @MainActor
    func testPlaysThatLeaveWithTheCutOneLeaveTheTopRowInPlace() async throws {
        let titles = ListTopRowTests.numbered("Play", 200)
        let plays = titles.map { title in
            var play = HistoryFixture.manyPlays[0]
            play.id = title
            play.track.trackId = title
            play.track.display.title = title
            return play
        }
        let (screen, library) = try await history(
            FakeHistory(plays: plays, people: HistoryFixture.people),
            showing: .button(containing: "Play 000")
        )
        try await screen.scroll(3000)
        try await screen.untilSettled("History to scroll")
        let top = try topRow("Play ", on: screen)
        let index = try XCTUnwrap(titles.firstIndex { top.contains($0) })

        try await assertStays(titles[index], on: screen) {
            library.handle.publishHistory(Array(plays[..<5] + plays[index...]))
        }
    }

    @MainActor
    func testRowsAheadOfTheirCountLeaveHistorysEndInPlace() async throws {
        let (screen, library) = try await history(
            FakeHistory(plays: HistoryFixture.manyPlays, people: HistoryFixture.people),
            showing: .button(containing: "Track 1-01")
        )
        try await screen.scrollToEnd()
        try await screen.untilSettled("History to scroll to its end")
        let before = try await screen.element(.button(containing: "Track 3-13")).frame

        library.line.hold(read: "ListCountSubscription")
        library.handle.publishHistory([HistoryFixture.laterPlay] + HistoryFixture.manyPlays)
        try await screen.untilSettled("History to take the new rows")
        XCTAssertTrue(library.line.handOn(read: "ListCountSubscription"))
        try await screen.untilSettled("History to take their count")

        let after = try XCTUnwrap(screen.find(.button(containing: "Track 3-13"))).frame
        XCTAssertEqual(after.minY, before.minY, accuracy: 0.5)
    }

    @MainActor
    func testAPlayThatArrivesBehindAnAlbumLeavesTheTopRowInPlace() async throws {
        let (screen, library) = try await history(
            FakeHistory(plays: HistoryFixture.manyPlays, people: HistoryFixture.people),
            showing: .button(containing: "Track 1-01")
        )
        try await screen.scroll(600)
        try await screen.untilSettled("History to scroll")
        let row = try await screen.element(.button(containing: "Track 1-14"))
        let before = row.frame
        try await screen.activate(row)
        try await screen.untilSettled("the album to list its tracks") {
            screen.work.work(of: "AlbumTrackRow") != nil
        }

        library.handle.publishHistory([HistoryFixture.laterPlay] + HistoryFixture.manyPlays)
        try await screen.untilSettled("History to take the new play")
        let over = try await screen.performing(
            .history(.backFromPlayedAlbum),
            settling: "History to return"
        ) {
            try await screen.tap(.button("History"))
        }

        let after = try await screen.element(.button(containing: "Track 1-14")).frame
        XCTAssertEqual(after.minY, before.minY, accuracy: 0.5)
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "listView.history" }.map(\.arguments),
            ["everyone", "everyone"]
        )
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }

    @MainActor
    func testAtItsTopHistoryShowsAPlayThatArrives() async throws {
        let (screen, library) = try await history(
            FakeHistory(plays: HistoryFixture.manyPlays, people: HistoryFixture.people),
            showing: .button(containing: "Track 1-01")
        )
        let first = try await screen.element(.button(containing: "Track 1-01")).frame

        let over = try await screen.performing(
            .history(.playArrivesAtTop),
            settling: "History to take the new play"
        ) {
            library.handle.publishHistory(
                [HistoryFixture.laterPlay] + HistoryFixture.manyPlays
            )
        }

        let arrived = try XCTUnwrap(screen.find(.button(containing: "Track 4-01"))).frame
        XCTAssertEqual(arrived.minY, first.minY, accuracy: 0.5)
        let second = try XCTUnwrap(screen.find(.button(containing: "Track 1-01"))).frame
        XCTAssertGreaterThan(second.minY, arrived.minY)
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }

    @MainActor
    func testAPersonsPlaysShowFromTheFirstOne() async throws {
        let (screen, library) = try await history(
            FakeHistory(plays: HistoryFixture.manyPlays, people: HistoryFixture.people),
            showing: .button(containing: "Track 1-01")
        )
        let first = try await screen.element(.button(containing: "Track 1-01")).frame
        try await screen.scroll(600)
        try await screen.tap(.button("Everyone"))
        _ = try await screen.element(.button(HistoryFixture.ana.name))
        let over = try await screen.counting("choosing Ana in a scrolled History's menu") {
            try await screen.tap(.button(HistoryFixture.ana.name))
            try await screen.untilSettled("History to name Ana") {
                screen.find(.button(HistoryFixture.ana.name)) != nil
            }
            return WorkBudgets.overBudget(
                .history(.showAPersonsPlaysWhenScrolled),
                counter: screen.work
            )
        }
        let shown = try await screen.element(.button(containing: "Track 1-01")).frame
        XCTAssertEqual(shown.minY, first.minY, accuracy: 0.5)
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "listView.history" }.map(\.arguments),
            ["everyone", HistoryFixture.ana.member]
        )
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
    }
}
