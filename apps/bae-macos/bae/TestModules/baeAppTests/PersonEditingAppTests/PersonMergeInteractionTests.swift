import AppKit
import BaeKit
import FakeCore
import Testing

@testable import LibraryKit
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baePeopleTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The person merges the artist with a composer, up to the sheet's last step,
/// in a window of the test's own over a fake core
/// (`FakePeopleState.runLibrary`).
///
/// Spec, §2.3, *Editing a person*: **Merge…** opens a sheet on a Mac whose
/// field finds the other person among everyone bae knows, not the page's own
/// person; picking one shows both people, each with the sections their page has
/// and how many tiles or rows each lists, and asks which of the two names the
/// page keeps.
@MainActor
@Suite("Merging a person with another")
struct PersonMergeInteractionTests {
    @Test(
        "Merge… in the page's menu opens the sheet that finds the other person"
    )
    func mergeOpensTheFinder() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            let more = try run.moreMenuPoint()

            try await run.withKeyFocus {
                let over = try await run.overBudget(
                    .personSheet(.openMergeSheet),
                    settling: "the merge sheet to open and the menu to close",
                    until: {
                        run.window.attachedSheet != nil
                            && OpenMenu.lines() == nil
                    }
                ) {
                    try await run.choose("Merge…", fromMenuAt: more)
                }

                let words = try run.layerWords(
                    in: try #require(run.window.attachedSheet)
                )
                #expect(
                    words.contains("Merge Artist with"),
                    "the sheet shows \(words)"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("The sheet's title follows the person's name")
    func theFinderFollowsThePersonsName() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let sheet = try await run.openMergeSheet()

                run.handle.fakePeople.publishHead(
                    BridgePersonHead(
                        personId: FakePeopleState.personId("Artist"),
                        name: "Renamed Artist",
                        picture: nil,
                        alsoKnownAs: nil,
                        linked: [],
                        unlinked: [.musicBrainz, .discogs]
                    ),
                    for: FakePeopleState.personId("Artist")
                )

                try await run.settled("the sheet to show the new name") {
                    try run.layerWords(in: sheet)
                        .contains("Merge Renamed Artist with")
                }
            }
        }
    }

    @Test("The sheet closes when the library no longer has the person")
    func theFinderClosesWhenThePersonLeaves() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                _ = try await run.openMergeSheet()

                run.handle.fakePeople.publishHead(
                    nil,
                    for: FakePeopleState.personId("Artist")
                )

                try await run.settled("the merge sheet to close") {
                    run.window.attachedSheet == nil
                }
            }
        }
    }

    @Test("Typing in the sheet's field lists the people it finds")
    func typingListsThePeopleFound() async throws {
        let clock = ManualClock()
        try await PeopleWindow.open(
            .artists,
            listing: "Artist",
            debounceClock: clock
        ) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let sheet = try await run.openMergeSheet()
                try await run.focusField(of: sheet, named: "Name")
                let typing = try #require(sheet.firstResponder as? NSTextView)

                let over = try await run.overBudget(
                    .personSheet(.findMergePerson),
                    settling: "the people found to list",
                    until: {
                        try !run.layerWords(in: sheet)
                            .contains { $0.hasPrefix("Composer 02") }
                    }
                ) {
                    typing.insertText(
                        "01",
                        replacementRange: typing.selectedRange()
                    )
                    try await clock.untilSleeps(begun: 1)
                    clock.advance(by: .milliseconds(200))
                }

                let words = try run.layerWords(in: sheet)
                #expect(
                    words.contains { $0.hasPrefix("Composer 01") },
                    "the sheet shows \(words)"
                )
                #expect(
                    !words.contains { $0.hasPrefix("Artist") },
                    "the sheet lists the page's own person: \(words)"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A click on a found person picks them")
    func clickPicksThePerson() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let sheet = try await run.openMergeSheet()
                let found = try await run.layerControl(
                    containing: "Composer 01",
                    "the found Composer 01"
                )

                let over = try await run.overBudget(
                    .personSheet(.pickMergePerson),
                    settling: "Merge… to be enabled",
                    until: {
                        try run.enabledLayerControl(named: "Merge…", in: sheet)
                            != nil
                    }
                ) {
                    try run.press(found)
                }

                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// SwiftUI runs a view's `onChange` a few times in one display frame and
    /// drops the later changes.
    @Test("Letters typed at once reach the finder's search, whole")
    func eachLetterTypedAtOnceReachesTheFinder() async throws {
        let name = "Person" + HostedInput.lettersTypedAtOnce
        let clock = ManualClock()
        try await PeopleWindow.open(
            .artists,
            listing: "Artist",
            debounceClock: clock
        ) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let sheet = try await run.openMergeSheet()
                try await run.focusField(of: sheet, named: "Name")
                let typing = try #require(sheet.firstResponder as? NSTextView)
                try await HostedInput.insertEachLetter(name, into: typing) {
                    typed in
                    // Each letter ends the pause and begins another.
                    try await clock.untilSleeps(begun: typed.count)
                }
                clock.advance(by: .milliseconds(200))
                try await run.settled("the whole name's search") {
                    run.calls("people.subscribeListView")
                        .contains { $0.contains("text: \"\(name)\"") }
                }
            }
        }
    }

    @Test("A new text in the field drops the picked person")
    func aNewTextDropsThePickedPerson() async throws {
        let clock = ManualClock()
        try await PeopleWindow.open(
            .artists,
            listing: "Artist",
            debounceClock: clock
        ) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let sheet = try await run.openMergeSheet()
                try await run.type(
                    "Composer 0",
                    intoFieldOf: sheet,
                    named: "Name"
                )
                try run.press(
                    try await run.layerControl(
                        containing: "Composer 01",
                        "the found Composer 01"
                    )
                )
                try await run.settled("Merge… to be enabled") {
                    try run.enabledLayerControl(named: "Merge…", in: sheet)
                        != nil
                }
                #expect(try await run.foundSelected() == [true, false])
                try await run.focusField(of: sheet, named: "Name")
                let typing = try #require(sheet.firstResponder as? NSTextView)

                // The new text still finds the person picked before.
                let over = try await run.overBudget(
                    .personSheet(.findMergePerson),
                    settling: "Merge… to be off",
                    until: {
                        try run.enabledLayerControl(named: "Merge…", in: sheet)
                            == nil
                    }
                ) {
                    typing.selectAll(nil)
                    typing.insertText(
                        "Composer",
                        replacementRange: typing.selectedRange()
                    )
                    try await clock.untilSleeps(begun: 2)
                    clock.advance(by: .milliseconds(200))
                    try await run.settled("the new text's search") {
                        run.calls("people.subscribeListView")
                            .contains { $0.contains("text: \"Composer\"") }
                    }
                }

                #expect(try await run.foundSelected() == [false, false])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Merge… shows both people and asks which name the page keeps")
    func mergeShowsThePreview() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let sheet = try await run.openMergeSheet()
                try run.press(
                    try await run.layerControl(
                        containing: "Composer 01",
                        "the found Composer 01"
                    )
                )
                let merge = try await run.layerControl(
                    named: "Merge…",
                    "the sheet's Merge…"
                )

                let over = try await run.overBudget(
                    .personSheet(.previewMerge),
                    settling: "the preview to show",
                    until: {
                        try run.layerWords(in: sheet)
                            .contains("Merge Artist and Composer 01?")
                    }
                ) {
                    try run.press(merge)
                }

                let words = try run.layerWords(in: sheet)
                #expect(
                    words.contains("Which name does the page keep?"),
                    "the sheet shows \(words)"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}

extension PersonMergeInteractionTests {
    @Test("A person found above the rows on screen leaves them in place")
    func peopleFoundAboveLeaveTheTopPersonInPlace() async throws {
        let found = (10..<22).map { Self.candidate($0) }
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            let publish = {
                (candidates: [BridgeMergeCandidate], moved: Int64) in
                run.handle.fakePeople.publishMergeCandidates(
                    candidates,
                    personId: FakePeopleState.personId("Artist"),
                    for: "",
                    topRowMovedBy: moved
                )
            }
            publish(found, 0)
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                // The sheet lists everyone until the person types.
                let sheet = try await run.openMergeSheet()
                _ = try await run.layerControl(
                    containing: "Composer 10",
                    "the found Composer 10"
                )
                let list = try #require(
                    sheet.contentView?
                        .firstDescendant(ofType: NSScrollView.self)
                )
                // Halfway down Composer 12, so Composer 14 is in view.
                let scrolled = 2.5 * MacLibraryRow.coveredHeight
                try await list.wheel(to: scrolled)
                let held =
                    try await run.layerControl(
                        containing: "Composer 14",
                        "the found Composer 14"
                    )
                    .node.center(in: sheet)

                // A sync adds someone who sorts before everyone found.
                publish([Self.candidate(9)] + found, 1)
                try await run.settled("the person added to arrive")

                let after =
                    try await run.layerControl(
                        containing: "Composer 14",
                        "the found Composer 14"
                    )
                    .node.center(in: sheet)
                #expect(after == held)
                try await list.wheel(to: 0)
                _ = try await run.layerControl(
                    containing: "Composer 09",
                    "the added Composer 09"
                )
            }
        }
    }

    @Test(
        "At the finder's end, rows that answer before their count move no row"
    )
    func mergeFinderRowsAheadOfTheirCountMoveNoRowAtTheEnd() async throws {
        let found = (10..<50).map { Self.candidate($0) }
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            let publish = {
                (candidates: [BridgeMergeCandidate], moved: Int64) in
                run.handle.fakePeople.publishMergeCandidates(
                    candidates,
                    personId: FakePeopleState.personId("Artist"),
                    for: "",
                    topRowMovedBy: moved
                )
            }
            publish(found, 0)
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let sheet = try await run.openMergeSheet()
                _ = try await run.layerControl(
                    containing: "Composer 10",
                    "the found Composer 10"
                )
                let list = try #require(
                    sheet.contentView?
                        .firstDescendant(ofType: NSScrollView.self)
                )
                let document = try #require(list.documentView)
                try await list.wheel(
                    to: document.frame.height - list.contentView.bounds.height
                )
                try await run.settled()
                func lastFound() async throws -> CGPoint {
                    try await run.layerControl(
                        containing: "Composer 49",
                        "the found Composer 49"
                    )
                    .node.center(in: sheet)
                }
                let held = try await lastFound()

                // Someone who sorts before everyone found arrives, and the
                // rows answer before their count.
                let height = document.frame.height
                run.app.line.hold(read: "PeopleListCountSubscription")
                publish([Self.candidate(9)] + found, 1)
                try await run.settled("the person added to arrive")
                #expect(document.frame.height > height)
                #expect(try await lastFound() == held)

                run.app.line.release(call: "PeopleListCountSubscription")
                try await run.settled("the count to arrive")
                #expect(try await lastFound() == held)
            }
        }
    }

    @Test("A late answer for the text typed first changes no found person")
    func aLateAnswerForAnEarlierTextChangesNoRow() async throws {
        let clock = ManualClock()
        try await PeopleWindow.open(
            .artists,
            listing: "Artist",
            debounceClock: clock
        ) { run in
            for (text, number) in [("a", 11), ("ab", 12)] {
                run.handle.fakePeople.publishMergeCandidates(
                    [Self.candidate(number)],
                    personId: FakePeopleState.personId("Artist"),
                    for: text,
                    topRowMovedBy: 0
                )
            }
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let sheet = try await run.openMergeSheet()
                try await run.focusField(of: sheet, named: "Name")
                let typing = try #require(sheet.firstResponder as? NSTextView)
                let reads = [
                    "PeopleListViewSubscription",
                    "PeopleListCountSubscription",
                ]
                for read in reads {
                    run.app.line.hold(read: read)
                }

                for (typed, text) in ["a", "ab"].enumerated() {
                    typing.insertText(
                        String(text.suffix(1)),
                        replacementRange: typing.selectedRange()
                    )
                    try await clock.untilSleeps(begun: typed + 1)
                    clock.advance(by: .milliseconds(200))
                    try await run.settled("the search for \(text)") {
                        run.calls("people.subscribeListView")
                            .contains { $0.contains("text: \"\(text)\"") }
                    }
                }
                for read in reads {
                    run.app.line.release(call: read)
                }
                try await run.settled("the later text's people to list") {
                    try run.layerWords(in: sheet)
                        .contains { $0.hasPrefix("Composer 12") }
                }

                let words = try run.layerWords(in: sheet)
                #expect(
                    !words.contains { $0.hasPrefix("Composer 11") },
                    "the sheet shows \(words)"
                )
            }
        }
    }

    @Test(
        "A search after one that found one person asks for as many rows as the first did"
    )
    func aSearchAfterOnePersonReadsTheRowsListed() async throws {
        let found = (10..<22).map { Self.candidate($0) }
        let clock = ManualClock()
        try await PeopleWindow.open(
            .artists,
            listing: "Artist",
            debounceClock: clock
        ) { run in
            for (text, rows) in [
                ("", found), ("x", [found[0]]), ("xy", found),
            ] {
                run.handle.fakePeople.publishMergeCandidates(
                    rows,
                    personId: FakePeopleState.personId("Artist"),
                    for: text,
                    topRowMovedBy: 0
                )
            }
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let sheet = try await run.openMergeSheet()
                _ = try await run.layerControl(
                    containing: "Composer 13",
                    "the listed Composer 13"
                )
                let first = try run.lastRowsOnScreen("peopleList.setVisible")
                try await run.type("x", intoFieldOf: sheet, named: "Name")
                try await clock.untilSleeps(begun: 1)
                clock.advance(by: .milliseconds(200))
                _ = try await run.layerControl(
                    containing: "Composer 10",
                    "the found Composer 10"
                )
                let typing = try #require(sheet.firstResponder as? NSTextView)

                typing.insertText("y", replacementRange: typing.selectedRange())
                try await clock.untilSleeps(begun: 2)
                clock.advance(by: .milliseconds(200))

                _ = try await run.layerControl(
                    containing: "Composer 13",
                    "the found Composer 13"
                )
                #expect(
                    try run.lastRowsOnScreen("peopleList.setVisible") == first
                )
            }
        }
    }

    private static func candidate(_ number: Int) -> BridgeMergeCandidate {
        let name = String(format: "Composer %02d", number)
        return BridgeMergeCandidate(
            found: BridgeArtistSearchResult(
                artist: BridgeExistingPerson(
                    personId: "found-\(number)",
                    name: name,
                    sortName: nil,
                    musicbrainzArtistId: nil,
                    discogsArtistId: nil
                ),
                image: nil,
                matchedOtherName: nil,
                says: nil
            ),
            sections: []
        )
    }

    @Test(
        "A failed search says why in the list's place, and Retry runs it again"
    )
    func failedSearchOffersRetry() async throws {
        let failure = BridgeError.Diagnostic(
            category: .databaseBusy,
            detail: "locked"
        )
        let line = try #require(DisplayError(failure)).line
        let clock = ManualClock()
        try await PeopleWindow.open(
            .artists,
            listing: "Artist",
            debounceClock: clock
        ) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let sheet = try await run.openMergeSheet()
                try await run.typeFailingSearch(
                    failure,
                    into: sheet,
                    clock: clock
                )
                let retry = try await run.layerControl(
                    named: "Retry",
                    "the failed search's Retry"
                )
                _ = try await run.layerControl(
                    named: "Details",
                    "the failed search's Details"
                )
                let failed = try run.layerWords(in: sheet)
                #expect(failed.contains(line), "the sheet shows \(failed)")
                #expect(
                    !failed.contains { $0.hasPrefix("Composer 01") },
                    "the sheet shows \(failed)"
                )

                run.handle.fakePeople.mergeFind.error.change { $0 = nil }
                let asked = run.calls("people.subscribeListView").count
                let over = try await run.overBudget(
                    .personSheet(.retryMergeFind),
                    settling: "the people found to list",
                    until: {
                        try run.layerWords(in: sheet)
                            .contains { $0.hasPrefix("Composer 01") }
                    }
                ) {
                    try run.press(retry)
                }

                let again = run.calls("people.subscribeListView")
                    .dropFirst(asked)
                #expect(
                    again.count == 1
                        && again.allSatisfy {
                            $0.contains("text: \"Composer 0\"")
                        },
                    "Retry asked \(again)"
                )
                let words = try run.layerWords(in: sheet)
                #expect(!words.contains(line), "the sheet shows \(words)")
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}

extension PersonMergeInteractionTests {
    @Test("A new text takes away a failed search's error and Retry")
    func aNewTextTakesTheFailedSearchesWordsAway() async throws {
        let failure = BridgeError.Diagnostic(
            category: .databaseBusy,
            detail: "locked"
        )
        let line = try #require(DisplayError(failure)).line
        let clock = ManualClock()
        try await PeopleWindow.open(
            .artists,
            listing: "Artist",
            debounceClock: clock
        ) { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let sheet = try await run.openMergeSheet()
                try await run.typeFailingSearch(
                    failure,
                    into: sheet,
                    clock: clock
                )
                _ = try await run.layerControl(
                    named: "Retry",
                    "the failed search's Retry"
                )
                run.handle.fakePeople.mergeFind.error.change { $0 = nil }
                let typing = try #require(sheet.firstResponder as? NSTextView)

                let over = try await run.overBudget(
                    .personSheet(.findMergePerson),
                    settling: "the people found to list",
                    until: {
                        try run.layerWords(in: sheet)
                            .contains { $0.hasPrefix("Composer 01") }
                    }
                ) {
                    typing.insertText(
                        "1",
                        replacementRange: typing.selectedRange()
                    )
                    try await clock.untilSleeps(begun: 2)
                    clock.advance(by: .milliseconds(200))
                }

                let words = try run.layerWords(in: sheet)
                #expect(
                    !words.contains(line) && !words.contains("Retry"),
                    "the sheet shows \(words)"
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}

extension HarnessWindow {
    /// Opens the merge sheet of the picked artist's page, as setup.
    func openMergeSheet() async throws -> NSWindow {
        try await chooseFromPageMenu("Merge…")
        let sheet = try await openSheet()
        try await settled("the merge sheet to list its field") {
            try layerWords(in: sheet).contains("Merge Artist with")
        }
        return sheet
    }

    /// Types a text into the merge sheet's field while core fails the search
    /// with `failure`, and lets the typing pause pass on `clock`.
    fileprivate func typeFailingSearch(
        _ failure: BridgeError,
        into sheet: NSWindow,
        clock: ManualClock
    ) async throws {
        handle.fakePeople.mergeFind.error.change { $0 = failure }
        try await type("Composer 0", intoFieldOf: sheet, named: "Name")
        try await clock.untilSleeps(begun: 1)
        clock.advance(by: .milliseconds(200))
    }

    /// Whether the merge sheet's rows of Composer 01, whom the test picks,
    /// and Composer 02 read as selected.
    func foundSelected() async throws -> [Bool] {
        [
            try await layerControl(
                containing: "Composer 01",
                "the found Composer 01"
            )
            .node.selected == true,
            try await layerControl(
                containing: "Composer 02",
                "the found Composer 02"
            )
            .node.selected == true,
        ]
    }
}
