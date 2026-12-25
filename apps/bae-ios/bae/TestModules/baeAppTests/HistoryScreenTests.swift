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
        _ = try await screen.element(.button(containing: "Track 1-03"))
        XCTAssertEqual(
            library.line.calls.all.map(\.name).filter { $0 == "albumHead.setId" },
            ["albumHead.setId"]
        )
    }
}
