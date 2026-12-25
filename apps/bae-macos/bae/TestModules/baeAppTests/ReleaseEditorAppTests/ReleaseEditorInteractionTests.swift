import AppKit
import BaeKit
import FakeCore
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeReleaseEditorTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

@MainActor
@Suite("Edit a library release", .serialized)
struct ReleaseEditorInteractionTests {
    @Test("Edit opens the release's form")
    func opensEditRelease() async throws {
        try await EditorFixture.open(
            handle: EditorFixture.handle()
        ) { run in
            try await EditorFixture.openEditMenu(in: run)
            let over = try await run.overBudget(
                .releaseEditor(.openLibraryReleaseEditor)
            ) {
                try OpenMenu.press("Edit…")
            }
            let sheet = try #require(run.window.attachedSheet)
            let words = try run.layerWords(in: sheet)
            #expect(words.contains("Edit release"))
            let fields = try AccessibilityTree.layerNodes(in: sheet)
            // The line under the header's title names the album.
            let texts = fields.compactMap(\.textWords)
            let heading = try #require(texts.firstIndex(of: "Edit release"))
            #expect(
                texts.dropFirst(heading + 1).first
                    == EditorFixture.album.album.title
            )
            try EditorFixture.expectTitle(
                EditorFixture.album.album.title,
                in: sheet,
                run: run
            )
            #expect(
                fields.contains {
                    run.names($0).contains("Cancel") && !$0.enabled
                }
            )
            #expect(words.contains { $0.contains(EditorFixture.kept[0]) })
            #expect(
                run.calls("openReleaseEdit") == [EditorFixture.album.release.id]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Removing an artist updates the dropdown and the field")
    func removesReleaseArtist() async throws {
        try await EditorFixture.open(
            handle: EditorFixture.handle()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let (field, remove) = try await EditorFixture.openArtistDropdown(
                in: run,
                removing: EditorFixture.removed
            )
            #expect(field.window !== remove.window)
            let rows = try run.layerWords(in: remove.window)
            for name in EditorFixture.kept {
                #expect(rows.contains("Remove \(name)"))
            }

            let over = try await run.overBudget(
                .releaseEditor(.removeLibraryReleaseArtist)
            ) {
                try run.press(remove)
            }
            let dropdown = try run.layerWords(in: remove.window)
            let credits = try run.layerWords(in: field.window)
            for words in [dropdown, credits] {
                #expect(!words.contains { $0.contains(EditorFixture.removed) })
                for name in EditorFixture.kept {
                    #expect(words.contains { $0.contains(name) })
                }
            }
            let removed = PreviewData.libraryCredits([EditorFixture.removed])[0]
            let edit = BridgeCreditsEdit.remove(
                credit: BridgeCreditPlace(
                    at: UInt32(EditorFixture.kept.count),
                    artist: removed.credited.artist
                )
            )
            #expect(
                run.calls("releaseEdit.withAlbumPeopleEdit") == ["\(edit)"]
            )
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}

extension ReleaseEditorInteractionTests {
    @Test("Close dismisses the editor without saving")
    func closesEditRelease() async throws {
        try await EditorFixture.open(
            handle: EditorFixture.handle()
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let close = try await run.layerControl(
                named: "Close",
                "the editor's Close button"
            )
            let over = try await run.overBudget(
                .releaseEditor(.closeLibraryReleaseEditor),
                settling: "the editor to close",
                until: { run.window.attachedSheet == nil }
            ) {
                try run.press(close)
            }
            #expect(try run.enabledElement(named: "Album options").enabled)
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Return commits the album title to the form")
    func commitsAlbumTitle() async throws {
        let clock = ManualClock()
        try await EditorFixture.open(
            handle: EditorFixture.handle(),
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try await EditorFixture.typeTitle(in: run)
            let over = try await run.overBudget(
                .releaseEditor(.editReleaseAlbumTitle)
            ) {
                try #require(run.calls("releaseEdit.withField").isEmpty)
                try HostedInput.keyDown(.return, in: sheet)
            }
            try EditorFixture.expectTitle(
                EditorFixture.editedTitle,
                in: sheet,
                run: run
            )
            #expect(
                run.calls("releaseEdit.withField") == [
                    "albumTitle, \(EditorFixture.editedTitle)"
                ]
            )
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Cancel restores the library's title and artist credit")
    func cancelsReleaseEdits() async throws {
        try await EditorFixture.open(
            handle: EditorFixture.handle(),
            debounceClock: ManualClock()
        ) { run in
            let sheet = try await EditorFixture.openWithEditedTitle(in: run)
            let (_, remove) = try await EditorFixture.openArtistDropdown(
                in: run,
                removing: EditorFixture.removed
            )
            try run.press(remove)
            try await run.settled()
            try #require(
                try !run.layerWords(in: sheet)
                    .contains { $0.contains(EditorFixture.removed) }
            )
            try HostedInput.dispatch(.escape, in: remove.window)
            try await run.settled("the credit dropdown to close") {
                !remove.window.isVisible
            }
            let cancel = try await run.layerElement("Cancel")
            try #require(
                cancel.node.enabled,
                "Cancel must be enabled after a title edit."
            )
            let over = try await run.overBudget(
                .releaseEditor(.cancelLibraryReleaseEdits)
            ) {
                try run.press(cancel)
            }
            #expect(run.window.attachedSheet === sheet)
            try EditorFixture.expectTitle(
                EditorFixture.album.album.title,
                in: sheet,
                run: run
            )
            let nodes = try AccessibilityTree.layerNodes(in: sheet)
            #expect(
                nodes.contains { node in
                    run.names(node)
                        .contains {
                            $0.contains(EditorFixture.removed)
                        }
                }
            )
            #expect(
                nodes.contains {
                    run.names($0).contains("Cancel") && !$0.enabled
                }
            )
            #expect(
                run.calls("openReleaseEdit")
                    == Array(
                        repeating: EditorFixture.album.release.id,
                        count: 2
                    )
            )
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Save asks before dropping track data")
    func asksBeforeDroppingTrackData() async throws {
        let handle = try EditorCue.handleForTrackDataWarning()
        try await EditorFixture.open(handle: handle) { run in
            let sheet = try await openWithIgnoredCue(in: run)
            let save = try await run.layerControl(
                named: "Save",
                "the editor's Save button"
            )
            let over = try await run.overBudget(
                .releaseEditor(.askToDropReleaseTrackData)
            ) {
                try run.press(save)
                try await EditorFixture.waitForSaveRequest(1, in: run)
            }
            #expect(run.window.attachedSheet === sheet)
            let question = try #require(sheet.attachedSheet)
            let words = try run.layerWords(in: question)
            #expect(words.contains("Delete track data?"))
            #expect(words.contains("Cancel"))
            let calls = run.calls("saveReleaseEdit")
            #expect(calls.count == 1)
            #expect(
                calls.first?
                    .hasPrefix("\(EditorFixture.album.release.id), false, ")
                    == true
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Add credits the typed artist in the form")
    func addsReleaseArtist() async throws {
        let clock = ManualClock()
        try await EditorFixture.open(
            handle: EditorFixture.handle(people: EditorFixture.artistSearch()),
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let add = try await EditorFixture.typedArtist(in: run, clock: clock)
            let over = try await run.overBudget(
                .releaseEditor(.addLibraryReleaseArtist)
            ) {
                try run.press(add)
            }
            let sheet = try #require(run.window.attachedSheet)
            #expect(
                try run.layerWords(in: sheet)
                    .contains { $0.contains(EditorFixture.addedArtist) }
            )
            EditorFixture.expectNewCreditCall(in: run)
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Save shows the added artist on the album page")
    func savesReleaseArtist() async throws {
        let clock = ManualClock()
        let handle = EditorFixture.handle(
            people: EditorFixture.artistSearch(),
            save: EditorFixture.savedCredits
        )
        try await EditorFixture.open(
            handle: handle,
            debounceClock: clock
        ) { run in
            try await EditorFixture.openEditor(in: run)
            #expect(
                try !run.windowWords()
                    .contains { $0.contains(EditorFixture.addedArtist) }
            )
            let add = try await EditorFixture.typedArtist(in: run, clock: clock)
            try run.press(add)
            try await run.settled(
                "the edited release to receive the new credit"
            ) {
                !run.calls("releaseEdit.withAlbumPeopleEdit").isEmpty
            }
            EditorFixture.expectNewCreditCall(in: run)
            let sheet = try #require(run.window.attachedSheet)
            try await run.focus(sheet)
            let save = try await run.layerControl(
                named: "Save",
                "the editor's Save button"
            )
            let over = try await run.overBudget(
                .releaseEditor(.saveLibraryReleaseEdit)
            ) {
                try run.press(save)
                try await EditorFixture.waitForSaveRequest(1, in: run)
            }
            let calls = run.calls("saveReleaseEdit")
            try #require(calls.count == 1, "Save requests: \(calls)")
            #expect(
                calls.first?
                    .hasPrefix("\(EditorFixture.album.release.id), false, ")
                    == true
            )
            #expect(calls.first?.contains(EditorFixture.addedArtist) == true)
            if let open = run.window.attachedSheet {
                let words = try run.layerWords(in: open)
                Issue.record("The form stayed open after Save: \(words)")
                return
            }
            let links = try run.elements(of: .link).flatMap(run.names)
            for expected in EditorFixture.kept + [
                EditorFixture.removed, EditorFixture.addedArtist,
            ] {
                #expect(
                    links.contains(expected),
                    "The page's links: \(links)"
                )
            }
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
