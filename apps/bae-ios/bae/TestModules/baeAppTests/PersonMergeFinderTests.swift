import BaeKit
import BaeKitViews
import FakeCore
import SwiftUI
import XCTest

@testable import IosLibrary
@testable import baeAppTestSupport

/// The merge finder builds the rows near the screen, however many people it
/// finds, and its sheet is as tall as what it shows.
///
/// Spec, §9.2, *Long lists*, and **Merge…**.
final class PersonMergeFinderTests: HostedTestCase {
    @MainActor
    func testTheMergeFinderReadsTheRowsNearTheScreen() async throws {
        let (library, screen) = try await mergeFinder(over: Self.candidates(300))

        let report = try library.lastRowsOnScreen("peopleList.setVisible")
        XCTAssertLessThan(report.last - report.first + 1, 40)
        XCTAssertNil(screen.find(.button(containing: "Person 200")))

        try await screen.scroll(200 * Self.rowHeight, step: 10 * Self.rowHeight)
        try await screen.untilSettled("the list to show the rows scrolled to") {
            screen.find(.button(containing: "Person 200")) != nil
        }
    }

    @MainActor
    func testTheMergeSheetIsAsTallAsTheTwoPeopleItFinds() async throws {
        let (_, screen) = try await mergeFinder(over: Self.candidates(2))
        try await screen.untilSettled("the sheet to take its height")

        let scroll = try sheetScroll(of: screen)
        XCTAssertEqual(scroll.contentSize.height, Self.contentHeight(people: 2), accuracy: 0.5)
        // With no keyboard up, the system makes the sheet this much taller
        // than what it shows.
        XCTAssertEqual(scroll.bounds.height - scroll.contentSize.height, 26.5, accuracy: 0.5)
    }

    @MainActor
    func testTheMergeSheetOfManyPeopleIsAsTallAsTheSystemLetsItBe() async throws {
        let (_, screen) = try await mergeFinder(over: Self.candidates(300))
        try await screen.untilSettled("the sheet to take its height")

        let scroll = try sheetScroll(of: screen)
        XCTAssertEqual(scroll.contentSize.height, Self.contentHeight(people: 300), accuracy: 0.5)
        let sheet: UIView = try XCTUnwrap(screen.window.presentedControllers.last).view
        XCTAssertEqual(
            sheet.convert(sheet.bounds, to: screen.window).minY,
            screen.window.safeAreaInsets.top,
            accuracy: 0.5
        )
    }

    /// The scroll view of the sheet on screen.
    @MainActor
    private func sheetScroll(of screen: HostedScreen) throws -> UIScrollView {
        func first(under view: UIView) -> UIScrollView? {
            view as? UIScrollView ?? view.subviews.lazy.compactMap(first).first
        }
        let sheet = try XCTUnwrap(screen.window.presentedControllers.last)
        return try XCTUnwrap(first(under: sheet.view))
    }

    private static func candidates(_ count: Int) -> [BridgeMergeCandidate] {
        ListTopRowTests.numbered("Person", count).map(BridgeMergeCandidate.named)
    }

    /// A row of the finder: its picture, with the row's space above and below
    /// it.
    private static var rowHeight: CGFloat { ThemeSize.rowArtwork + 2 * ThemeSpace.compact }

    /// What the sheet shows under its bar: the name field and the people it
    /// finds, each a section.
    private static func contentHeight(people: Int) -> CGFloat {
        2 * ThemeSpace.section + ThemeSize.field + CGFloat(people) * rowHeight
    }
}

extension HostedTestCase {
    /// The merge finder over the `candidates` its field finds, once it lists
    /// them.
    @MainActor
    func mergeFinder(
        over candidates: [BridgeMergeCandidate]
    ) async throws -> (FakeLibrary, HostedScreen) {
        let library = FakeLibrary(
            handle: FakeAppHandle(
                albumRows: [],
                people: FakePeopleState(persons: [], mergeCandidates: candidates)
            )
        )
        let screen = try await HostedScreen.fakeSheet(
            PersonMergeSheet(personId: "kept", name: "Kept"),
            in: library,
            for: self
        )
        try await screen.untilSettled("the merge finder to list its people") {
            screen.find(.button(containing: "Person 000")) != nil
        }
        return (library, screen)
    }
}

extension BridgeMergeCandidate {
    /// A person the merge finder finds under `name`.
    static func named(_ name: String) -> BridgeMergeCandidate {
        BridgeMergeCandidate(
            found: BridgeArtistSearchResult(
                artist: BridgeExistingPerson(
                    personId: name,
                    name: name,
                    sortName: nil,
                    musicbrainzArtistId: nil,
                    discogsArtistId: nil
                ),
                image: nil,
                matchedOtherName: nil,
                says: nil
            ),
            sections: [.members]
        )
    }
}

extension FakeLibrary {
    /// The rows on screen as a list last reported them with `call`.
    @MainActor
    func lastRowsOnScreen(_ call: String) throws -> BridgeRowsOnScreen {
        let reported = try XCTUnwrap(line.calls.all.last { $0.name == call })
        let parts = reported.arguments.components(separatedBy: ", ")
        return BridgeRowsOnScreen(
            first: try XCTUnwrap(UInt64(parts[0])),
            last: try XCTUnwrap(UInt64(parts[1])),
            keepsTopRow: parts.last == "keeps"
        )
    }
}
