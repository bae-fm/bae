import BaeKit
import FakeCore
import Testing

@testable import Fixtures
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeGridTestSupport
@testable import baeReleaseEditorTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

extension ReleaseEditorInteractionTests {
    @Test("A save that the library's close ends logs no error")
    func aSaveThatTheCloseEndsLogsNoError() async throws {
        let ended: EditorFixture.Save = { _, _, _ in
            throw BridgeError.ShuttingDown
        }
        let handle = EditorFixture.handle(save: ended)
        try await EditorFixture.open(
            handle: handle,
            debounceClock: ManualClock()
        ) { run in
            let sheet = try await EditorFixture.openWithEditedTitle(in: run)
            let save = try await run.layerControl(
                named: "Save",
                "the editor's Save button"
            )
            let logged = LogCapture()
            let over = try await LogCapture.$current.withValue(logged) {
                try await run.overBudget(
                    .releaseEditor(.endReleaseSaveByClose)
                ) {
                    try run.press(save)
                }
            }
            #expect(
                !logged.lines.contains { $0.hasPrefix("error") },
                "\(logged.lines)"
            )
            #expect(run.calls("saveReleaseEdit").count == 1)
            #expect(run.window.attachedSheet === sheet)
            #expect(sheet.attachedSheet == nil)
            #expect(
                try !run.layerWords(in: sheet)
                    .contains { $0.contains("Save failed") }
            )
            try EditorFixture.expectTitle(
                EditorFixture.editedTitle,
                in: sheet,
                run: run
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("A Clear metadata that the library's close ends logs no error")
    func aReplaceThatTheCloseEndsLogsNoError() async throws {
        let handle = EditorFixture.handle(
            opening: linkedForm(),
            change: { snapshot, edit in
                if case .clear = edit { throw BridgeError.ShuttingDown }
                return try EditorFixture.change(snapshot, edit)
            }
        )
        try await EditorFixture.open(handle: handle) { run in
            try await EditorFixture.openEditor(in: run)
            let sheet = try #require(run.window.attachedSheet)
            let shown = try run.layerWords(in: sheet)
            let confirm = try await metadataConfirmation(
                "Clear metadata",
                in: run
            )
            let logged = LogCapture()
            let over = try await LogCapture.$current.withValue(logged) {
                try await run.overBudget(
                    .releaseEditor(.endReleaseClearByClose)
                ) {
                    try await confirmMetadata(
                        confirm,
                        call: "clearReleaseEdit",
                        in: run
                    )
                }
            }
            #expect(
                !logged.lines.contains { $0.hasPrefix("error") },
                "\(logged.lines)"
            )
            #expect(run.window.attachedSheet === sheet)
            #expect(sheet.attachedSheet == nil)
            // The form as it was before the clear, with no line of a failure.
            #expect(try run.layerWords(in: sheet) == shown)
            expectMetadataRequest("clearReleaseEdit", in: run)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
