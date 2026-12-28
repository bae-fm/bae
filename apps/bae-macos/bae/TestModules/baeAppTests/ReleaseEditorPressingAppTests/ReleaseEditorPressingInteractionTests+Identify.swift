import AppKit
import BaeKit
import FakeCore
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ReleaseEditing
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeReleaseEditorTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The release editor's Identify controls, and its waits on a busy
/// MusicBrainz, over the fake core. Spec §3.8.
extension ReleaseEditorPressingInteractionTests {
    @Test("Automatic asks core to identify the release and opens the search")
    func identifiesAutomatically() async throws {
        try await EditorFixture.open(handle: EditorFixture.handle()) { run in
            try await EditorFixture.openEditor(in: run)
            let automatic = try await run.layerControl(
                named: "Automatic",
                "the editor's Automatic"
            )
            let over = try await run.overBudget(
                .releaseEditor(.identifyReleaseAutomatically),
                settling: "the search to open and core to be asked",
                until: {
                    let words = try run.layerWords(in: automatic.window)
                    return run.calls("import.autoIdentifyRelease").count == 1
                        && words.contains("Back")
                }
            ) {
                try run.press(automatic)
            }
            #expect(
                run.calls("import.autoIdentifyRelease")
                    == [EditorFixture.album.release.id]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Back closes the search and shows the release summary again")
    func leavesTheSearch() async throws {
        try await EditorFixture.open(handle: EditorFixture.handle()) { run in
            try await EditorFixture.openEditor(in: run)
            let search = try await run.layerControl(
                named: "Search",
                "the editor's Search"
            )
            try run.press(search)
            let back = try await run.layerControl(
                named: "Back",
                "the search's Back"
            )
            let over = try await run.overBudget(
                .releaseEditor(.leaveReleaseSearch),
                settling: "the search to close",
                until: {
                    !(try run.layerWords(in: back.window)).contains("Back")
                }
            ) {
                try run.press(back)
            }
            let words = try run.layerWords(in: back.window)
            #expect(words.contains("Album title"))
            #expect(run.calls("releaseEdit.withField").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Picking a pressing applies its release to the form")
    func picksAPressing() async throws {
        try await EditorFixture.open(
            handle: EditorFixture.handle(prepare: { handle, _, _ in
                handle.fakeImport.candidateSearch.answer.change {
                    $0 = Self.settledSearch
                }
            })
        ) { run in
            try await EditorFixture.openEditor(in: run)
            let pressing = try await Self.searchedPressing(in: run)
            let over = try await run.overBudget(
                .releaseEditor(.pickReleasePressing),
                settling: "the form to show the picked release",
                until: {
                    try hasField(
                        named: "Album title",
                        value: EditorFixture.pickedTitle,
                        in: pressing.window,
                        run: run
                    )
                }
            ) {
                try run.press(pressing)
            }
            #expect(run.calls("applyReleaseEditCatalog").count == 1)
            #expect(run.calls("saveReleaseEdit").isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A picked pressing's apply says MusicBrainz is busy while it waits")
    func applyingSaysMusicBrainzIsBusy() async throws {
        let busy = "MusicBrainz is busy. Waiting…"
        let reading = "Reading the release from MusicBrainz…"
        var fake: FakeReleaseEditing?
        let handle = EditorFixture.handle(prepare: { handle, _, editing in
            handle.fakeImport.candidateSearch.answer.change {
                $0 = Self.settledSearch
            }
            fake = editing
        })
        let editing = try #require(fake)
        try await EditorFixture.open(handle: handle) { run in
            try await EditorFixture.openEditor(in: run)
            try await Self.pickAPressingThatKeepsApplying(in: run)
            let sheet = try #require(run.window.attachedSheet)

            let over = try await run.overBudget(
                .releaseEditor(.showReleaseApplyBusy),
                settling: "the busy line to show",
                until: { try run.layerWords(in: sheet).contains(busy) }
            ) {
                editing.owe(applyStep: .musicBrainzBusy)
            }

            editing.owe(applyStep: .readingRelease(catalog: .musicBrainz))
            try await run.settled("the read to be named again") {
                let words = try run.layerWords(in: sheet)
                return words.contains(reading) && !words.contains(busy)
            }
            #expect(
                run.app.line.handOnHeld(call: "applyReleaseEditCatalog")
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "A save a busy MusicBrainz keeps waiting says so, and Cancel stops it"
    )
    func savingSaysMusicBrainzIsBusy() async throws {
        let busy = "MusicBrainz is busy. Waiting…"
        var fake: FakeReleaseEditing?
        let handle = EditorFixture.handle(
            save: { _, _, _ in
                throw BridgeError.Diagnostic(
                    category: .internal,
                    detail: "The stopped save wrote."
                )
            },
            prepare: { _, _, editing in fake = editing }
        )
        let editing = try #require(fake)
        try await EditorFixture.open(handle: handle) { run in
            let sheet = try await EditorFixture.openWithEditedTitle(in: run)
            let save = try await run.layerControl(
                named: "Save",
                "the editor's Save button"
            )
            run.app.line.hold(call: "saveReleaseEdit")
            try run.press(save)
            try await run.settled("the save to be asked for") {
                !run.calls("saveReleaseEdit").isEmpty
            }

            let over = try await run.overBudget(
                .releaseEditor(.showReleaseSaveBusy),
                settling: "the busy line to show",
                until: { try run.layerWords(in: sheet).contains(busy) }
            ) {
                editing.owe(saveWaits: true)
            }

            let cancel = try await run.layerControl(
                named: "Cancel",
                "the editor's Cancel button"
            )
            let stopping = try await run.overBudget(
                .releaseEditor(.stopWaitingReleaseSave),
                settling: "the save to stop",
                until: { !(try run.layerWords(in: sheet).contains(busy)) }
            ) {
                try run.press(cancel)
            }
            #expect(run.calls("releaseSave.stop").count == 1)
            try EditorFixture.expectTitle(
                EditorFixture.editedTitle,
                in: sheet,
                run: run
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            #expect(stopping.isEmpty, "\(stopping.joined(separator: "\n"))")
        }
    }
}
