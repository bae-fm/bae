import AppKit
import BaeKit
import FakeCore
import Testing

@testable import Fixtures
@testable import MacServices
@testable import ShotsHarness
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

extension ReleaseEditorInteractionTests {
    /// Spec, §9, *Across the apps*: closing a sheet does not stop a write the
    /// person started there, and a failure that arrives afterwards shows in
    /// an alert.
    @Test("A save goes on after the editor closes, and its failure shows")
    func savingGoesOnAfterClose() async throws {
        let reason = BridgeValidationReason.emptyAlbumTitle
        let refuse: EditorFixture.Save = { _, _, _ in
            throw BridgeError.Diagnostic(
                category: .invalidEdit(reason: reason),
                detail: "The album has no title."
            )
        }
        let handle = EditorFixture.handle(save: refuse)
        try await EditorFixture.open(handle: handle) { run in
            _ = try await EditorFixture.openWithEditedTitle(in: run)
            let save = try await run.layerControl(
                named: "Save",
                "the editor's Save button"
            )
            let close = try await run.layerControl(
                named: "Close",
                "the editor's Close button"
            )
            run.app.line.hold(call: "saveReleaseEdit")
            let over = try await run.overBudget(
                .releaseEditor(.closeReleaseEditorWhileSaving),
                settling: "the failed save to show",
                until: { run.window.attachedSheet != nil }
            ) {
                try run.press(save)
                try await run.settled("the save to be asked for") {
                    !run.calls("saveReleaseEdit").isEmpty
                }
                try run.press(close)
                try await run.settled("the editor to close") {
                    run.window.attachedSheet == nil
                }
                #expect(
                    run.app.line.handOnHeld(call: "saveReleaseEdit"),
                    "Closing the editor ended the save"
                )
            }
            try Self.expectAlert(saying: reason.localizedMessage, in: run)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "A cover change goes on after its sheet closes, and its failure shows"
    )
    func changingTheCoverGoesOnAfterClose() async throws {
        let refusal = BridgeError.Diagnostic(
            category: .config,
            detail: "Test refusal"
        )
        let page = AlbumPageScreen.Shown()
        try await EditorFixture.open(
            handle: EditorMedia.handle(),
            shown: page
        ) { run in
            let albums = try #require(run.app.handle.albumArea)
            albums.changeCoverError.change { $0 = refusal }
            try await EditorFixture.openEditor(in: run)
            let cover = try await run.layerControl(
                named: "Change cover",
                "the editor's cover"
            )
            try run.press(cover)
            _ = try await run.layerControl(
                named: "Done",
                "the cover picker's Done button"
            )
            let picker = try #require(cover.window.attachedSheet)
            // The picker opens on the saved cover, so choose the other one.
            try await run.settled()
            try run.press(
                try EditorMedia.control(
                    EditorMedia.back.name,
                    in: picker,
                    run: run
                )
            )
            try await run.settled()
            let use = try EditorMedia.control(
                "Use as cover",
                in: picker,
                run: run
            )
            run.app.line.hold(call: "changeCover")
            let over = try await run.overBudget(
                .releaseEditor(.closeCoverPickerWhileSaving),
                settling: "the failed cover change to show",
                until: { run.window.attachedSheet != nil }
            ) {
                try run.press(LayerControl(window: picker, node: use.node))
                try await run.settled("the cover to be asked for") {
                    !run.calls("changeCover").isEmpty
                }
                // The album page closes its sheets as it closes.
                page.isShown = false
                try await run.settled("the page and its sheets to close") {
                    page.hasClosed && run.window.attachedSheet == nil
                }
                #expect(
                    run.app.line.handOnHeld(call: "changeCover"),
                    "Closing the cover picker ended the change"
                )
            }
            let line = try #require(DisplayError(refusal)).line
            try Self.expectAlert(saying: line, in: run)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A cover picked after the page closed waits for the pick before it")
    func coverPicksKeepTheirOrder() async throws {
        let page = AlbumPageScreen.Shown()
        try await EditorFixture.open(
            handle: EditorMedia.handle(),
            shown: page
        ) { run in
            try await EditorFixture.openEditor(in: run)
            run.app.line.hold(call: "changeCover")
            try run.press(try await Self.backAsCover(in: run))
            try await run.settled("the cover to be asked for") {
                run.calls("changeCover").count == 1
            }
            // The album page closes its sheets as it closes.
            page.isShown = false
            try await run.settled("the page and its sheets to close") {
                page.hasClosed && run.window.attachedSheet == nil
            }
            page.isShown = true
            try await run.settled("the album page to show again") {
                (try? run.enabledElement(named: "Album options")) != nil
            }
            try await EditorFixture.openEditor(in: run)
            let use = try await Self.backAsCover(in: run)
            let over = try await run.overBudget(
                .releaseEditor(.pickCoverWhileAnEarlierPickSaves),
                settling: "the second pick to wait",
                until: { run.calls("changeCover").count == 1 }
            ) {
                try run.press(use)
            }
            #expect(
                run.calls("changeCover").count == 1,
                "The second pick did not wait for the first"
            )
            #expect(run.app.line.handOnHeld(call: "changeCover"))
            try await run.settled("the second pick to follow") {
                run.calls("changeCover").count == 2
            }
            #expect(run.app.line.handOnHeld(call: "changeCover"))
            try await run.settled()
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    /// Opens the editor's Change cover sheet on the release's back image, and
    /// returns its **Use as cover**.
    private static func backAsCover(in run: HarnessWindow) async throws
        -> LayerControl
    {
        let cover = try await run.layerControl(
            named: "Change cover",
            "the editor's cover"
        )
        try run.press(cover)
        _ = try await run.layerControl(
            named: "Done",
            "the cover picker's Done button"
        )
        let picker = try #require(cover.window.attachedSheet)
        try await run.settled()
        try run.press(
            try EditorMedia.control(
                EditorMedia.back.name,
                in: picker,
                run: run
            )
        )
        try await run.settled()
        let use = try EditorMedia.control(
            "Use as cover",
            in: picker,
            run: run
        )
        return LayerControl(window: picker, node: use.node)
    }

    /// The app's alert is over the window and says `words`.
    private static func expectAlert(
        saying words: String,
        in run: HarnessWindow
    ) throws {
        let alert = try #require(
            run.window.attachedSheet,
            "The failure showed no alert"
        )
        #expect(try run.alertWords(in: alert).contains { $0.contains(words) })
    }
}
