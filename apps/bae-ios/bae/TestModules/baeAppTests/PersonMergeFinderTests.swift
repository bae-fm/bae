import BaeKit
import BaeKitViews
import FakeCore
import SwiftUI
import XCTest

@testable import IosLibrary
@testable import IosServices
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
        // The sheet asks for about 12 points more than it shows, because the
        // system draws it scaled down, and for 29 less, because the system
        // adds those above a keyboard. A hosted test shows no keyboard
        // (`HostedKeyboard`), so the sheet stays short of them.
        XCTAssertEqual(scroll.bounds.height - scroll.contentSize.height, -17.3, accuracy: 0.5)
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

    /// SwiftUI restarts a view's `task(id:)` a few times in one display frame
    /// and drops the later changes. The field's work on each letter takes long
    /// enough that few share a frame, so the test sets the search's text.
    @MainActor
    func testEachLetterTypedAtOnceReachesTheMergeSearch() async throws {
        let text = String(repeating: "abcdefghijklmnopqrstuvwxyz", count: 2)
        let library = FakeLibrary(
            handle: FakeAppHandle(
                albumRows: [],
                people: FakePeopleState(persons: [], mergeCandidates: Self.candidates(2))
            )
        )
        let search = MergeSearch(
            text: "",
            personId: "kept",
            reads: library.service.personEditorReads,
            onError: { _ in }
        )
        let screen = try await HostedScreen.fakeSheet(
            MergeSearchResults(search: search) { _ in },
            in: library,
            for: self
        )
        try await screen.untilSettled()

        for letter in text {
            search.text.append(letter)
            screen.turnRunLoop()
            // Lets a task that the change started run.
            await Task.yield()
        }
        try await screen.untilSettled()

        XCTAssertEqual(
            library.line.calls.all.last { $0.name == "people.subscribeListCount" },
            RecordedCall(
                "people.subscribeListCount",
                "\(BridgePeopleList.personMerge(personId: "kept", text: text))"
            )
        )
    }

    /// A search that fails as the one before it did says why too, in an alert
    /// over the sheet.
    @MainActor
    func testEachFailedMergeSearchSaysWhy() async throws {
        let library = FakeLibrary(
            handle: FakeAppHandle(
                albumRows: [],
                people: FakePeopleState(persons: [], mergeCandidates: Self.candidates(2))
            )
        )
        let failure = BridgeError.Diagnostic(category: .databaseBusy, detail: "locked")
        library.handle.fakePeople.mergeFind.error.change { $0 = failure }
        let why = HostedQuery.text(try XCTUnwrap(DisplayError(failure)).line)
        let screen = try await HostedScreen.fakeSheet(
            PersonMergeSheet(personId: "kept", name: "Kept"),
            in: library,
            for: self
        )
        try await screen.untilSettled("the first search to say why")
        XCTAssertNotNil(screen.find(why))
        assertSearched("", calls: library.line.calls.all[...])

        try await screen.settledTap(.button("OK"))
        XCTAssertNil(screen.find(why))

        let before = library.line.calls.all.count
        screen.work.startInteraction()
        try await screen.type("a")
        try await screen.untilSettled("the next search to say why")

        XCTAssertNotNil(screen.find(why))
        XCTAssertNotNil(screen.find(.button("OK")))
        assertSearched("a", calls: library.line.calls.all.dropFirst(before))
        for (view, work) in screen.work.allWork.sorted(by: { $0.key < $1.key }) {
            XCTAssertLessThanOrEqual(work.bodies, work.instances, "\(view) ran a body again")
        }
    }

    /// `calls` searched the people once, for `text`.
    private func assertSearched(
        _ text: String,
        calls: ArraySlice<RecordedCall>,
        file: StaticString = #filePath,
        line: UInt = #line
    ) {
        let list = BridgePeopleList.personMerge(personId: "kept", text: text)
        XCTAssertEqual(
            calls.filter { $0.name.hasPrefix("people.") }.sorted { $0.name < $1.name },
            [
                RecordedCall("people.subscribeListCount", "\(list)"),
                RecordedCall("people.subscribeListView", "\(list), 0, 0"),
            ],
            file: file,
            line: line
        )
    }

    /// The scroll view of the sheet on screen.
    @MainActor
    private func sheetScroll(of screen: HostedScreen) throws -> UIScrollView {
        let sheet: UIView = try XCTUnwrap(screen.window.presentedControllers.last).view
        return try XCTUnwrap(
            screen.views(of: UIScrollView.self).first { $0.isDescendant(of: sheet) }
        )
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
        return try XCTUnwrap(BridgeRowsOnScreen(recorded: reported.arguments))
    }
}
