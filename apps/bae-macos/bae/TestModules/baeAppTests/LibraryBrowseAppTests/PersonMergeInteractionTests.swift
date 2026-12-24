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
                    .openMergeSheet,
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
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
            try await run.pickPerson("Artist", showing: "Albums")
            try await run.withKeyFocus {
                let sheet = try await run.openMergeSheet()
                try await run.focusField(of: sheet, named: "Name")
                let typing = try #require(sheet.firstResponder as? NSTextView)

                let over = try await run.overBudget(
                    .findMergePerson,
                    settling: "the people found to list",
                    until: { true }
                ) {
                    typing.insertText(
                        "Composer 0",
                        replacementRange: typing.selectedRange()
                    )
                    try await run.settled("the people found to list") {
                        try run.layerWords(in: sheet)
                            .contains { $0.hasPrefix("Composer 02") }
                    }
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
                try await run.type(
                    "Composer 0",
                    intoFieldOf: sheet,
                    named: "Name"
                )
                let found = try await run.layerControl(
                    containing: "Composer 01",
                    "the found Composer 01"
                )

                let over = try await run.overBudget(
                    .pickMergePerson,
                    settling: "Merge… to be enabled",
                    until: { true }
                ) {
                    try run.press(found)
                    try await run.settled("Merge… to be enabled") {
                        try run.enabledLayerControl(named: "Merge…", in: sheet)
                            != nil
                    }
                }

                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("A new text in the field drops the picked person")
    func aNewTextDropsThePickedPerson() async throws {
        try await PeopleWindow.open(.artists, listing: "Artist") { run in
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
                let filled = try await run.foundFills()
                #expect(filled.picked != filled.other)
                try await run.focusField(of: sheet, named: "Name")
                let typing = try #require(sheet.firstResponder as? NSTextView)

                // The new text still finds the person picked before.
                let over = try await run.overBudget(
                    .findMergePerson,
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
                }

                let dropped = try await run.foundFills()
                #expect(dropped.picked == dropped.other)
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
                let merge = try await run.layerControl(
                    named: "Merge…",
                    "the sheet's Merge…"
                )

                let over = try await run.overBudget(
                    .previewMerge,
                    settling: "the preview to show",
                    until: { true }
                ) {
                    try run.press(merge)
                    try await run.settled("the preview to show") {
                        try run.layerWords(in: sheet)
                            .contains("Merge Artist and Composer 01?")
                    }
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

extension HarnessWindow {
    /// Opens the merge sheet of the picked artist's page, as setup.
    fileprivate func openMergeSheet() async throws -> NSWindow {
        try await chooseFromPageMenu("Merge…")
        let sheet = try await openSheet()
        try await settled("the merge sheet to list its field") {
            try layerWords(in: sheet).contains("Merge Artist with")
        }
        return sheet
    }

    /// The colours the merge sheet draws behind the rows of Composer 01,
    /// whom the test picks, and Composer 02.
    fileprivate func foundFills() async throws
        -> (picked: NSColor, other: NSColor)
    {
        (
            picked: try fill(
                of: try await layerControl(
                    containing: "Composer 01",
                    "the found Composer 01"
                )
            ),
            other: try fill(
                of: try await layerControl(
                    containing: "Composer 02",
                    "the found Composer 02"
                )
            )
        )
    }

    /// The colour a sheet draws in `row`, right of the row's words.
    private func fill(of row: LayerControl) throws -> NSColor {
        let view = try #require(row.window.contentView)
        let point = view.convert(
            HostedInput.point(
                of: row.node,
                in: row.window,
                xOffset: row.node.width / 2 - 16
            ),
            from: nil
        )
        let pixel = NSRect(origin: point, size: NSSize(width: 1, height: 1))
        return try SnapshotTestSupport.colour(
            in: try SnapshotTestSupport.bitmap(of: view, in: pixel),
            across: 0
        )
    }
}
