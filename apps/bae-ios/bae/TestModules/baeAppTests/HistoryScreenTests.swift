import BaeKit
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

    /// Hands on the fake's answers until `query` shows.
    @MainActor
    private func shows(_ screen: HostedScreen, _ query: HostedQuery) async throws {
        try await screen.untilSettled("\(query) to show") { screen.find(query) != nil }
    }

    @MainActor
    func testChoosingHistoryInThePersonsMenuListsThePlaysUnderTheirDays() async throws {
        let (screen, library) = try await library(HistoryFixture.withPlays)
        let over = try await screen.counting("opening History") {
            try await screen.tap(.button("History"))
            try await screen.untilSettled("History to list its plays") {
                screen.find(.button(containing: "Track 3-02")) != nil
            }
            return WorkBudgets.overBudget(.openHistory, counter: screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        _ = try await screen.element(.button(containing: "Track 1-01"))
        _ = try await screen.element(.button(containing: "Track 2-03"))
        _ = try await screen.element(.any(containing: HistoryWords.day(HistoryFixture.newerDay)))
        _ = try await screen.element(.any(containing: HistoryWords.day(HistoryFixture.olderDay)))
        _ = try await screen.element(.button("Everyone"))
        XCTAssertEqual(
            library.line.calls.all.map(\.name).filter { $0 == "listView.history" },
            ["listView.history"]
        )
    }

    @MainActor
    func testChoosingHistoryWithNoPlaysSaysNoPlaysYet() async throws {
        let (screen, _) = try await library(HistoryFixture.withoutPlays)
        let over = try await screen.counting("opening History with no plays") {
            try await screen.tap(.button("History"))
            try await screen.untilSettled("History to say it has no plays") {
                screen.find(.text("No plays yet")) != nil
            }
            return WorkBudgets.overBudget(.openEmptyHistory, counter: screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        _ = try await screen.element(.button("Everyone"))
    }

    @MainActor
    func testChoosingAPersonListsTheirPlaysAlone() async throws {
        let (screen, library) = try await library(HistoryFixture.withPlays)
        try await screen.tap(.button("History"))
        try await shows(screen, .button(containing: "Track 3-02"))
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
            return WorkBudgets.overBudget(.showAPersonsPlays, counter: screen.work)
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
        let (screen, library) = try await library(HistoryFixture.withPlays)
        try await screen.tap(.button("History"))
        try await shows(screen, .button(containing: "Track 3-02"))
        try await screen.tap(.button("Everyone"))
        let over = try await screen.counting("choosing Cleo in History's menu") {
            try await screen.tap(.button("Cleo"))
            try await screen.untilSettled("History to say Cleo has no plays") {
                screen.find(.text("No plays from Cleo")) != nil
            }
            return WorkBudgets.overBudget(.showAPersonWithNoPlays, counter: screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        _ = try await screen.element(.button("Cleo"))
        XCTAssertEqual(
            library.line.calls.all.filter { $0.name == "listView.history" }.map(\.arguments),
            ["everyone", HistoryFixture.cleo.member]
        )
    }

    @MainActor
    func testATapOnAPlayOpensItsAlbum() async throws {
        let (screen, library) = try await library(HistoryFixture.withPlays)
        try await screen.tap(.button("History"))
        try await shows(screen, .button(containing: "Track 2-03"))
        let row = try await screen.element(.button(containing: "Track 2-03"))
        let over = try await screen.counting("opening a play's album") {
            try row.activate(menus: screen.menus)
            try await screen.untilSettled("the album to list its tracks") {
                screen.work.work(of: "AlbumTrackRow") != nil
            }
            return WorkBudgets.overBudget(.openPlayedAlbum, counter: screen.work)
        }
        XCTAssertTrue(over.isEmpty, over.joined(separator: "\n"))
        _ = try await screen.element(.button(containing: "Track 1-03"))
        XCTAssertEqual(
            library.line.calls.all.map(\.name).filter { $0 == "albumHead.setId" },
            ["albumHead.setId"]
        )
    }
}
