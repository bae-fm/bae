import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import StorageManager
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// Spec, §9, *Across the apps*: closing a sheet does not stop a write the
/// person started there, and a failure that arrives afterwards shows in an
/// alert. The restore sheet closes by itself once its release no longer
/// waits for the file.
@MainActor
@Suite("Restoring a source file in the Storage manager", .serialized)
struct StorageManagerRestoreTests {
    private static let restoreWords = "Restore source file…"

    @Test("Retry goes on after the sheet closes, and its failure shows")
    func retryingGoesOnAfterTheSheetCloses() async throws {
        let refusal = BridgeError.Diagnostic(
            category: .config,
            detail: "Test refusal"
        )
        let release = StorageManagerFixture.local
        try await StorageManagerFixture.open { run, table in
            run.app.handle.fakeSync.retryOutboxError.change { $0 = refusal }
            // The harness's window takes the app's alert as the main
            // window.
            run.window.identifier = ErrorAlertWindow.main.identifier
            try await run.withKeyFocus {
                try await Self.openRestoreSheet(in: run, table: table)
                let retry = try await run.layerControl(
                    named: "Retry",
                    "the sheet's Retry button"
                )
                run.app.line.hold(call: "retryOutbox")
                let over = try await run.overBudget(
                    .storageManager(.closeRestoreSheetWhileRetrying),
                    settling: "the failed retry to show",
                    until: { run.window.attachedSheet != nil }
                ) {
                    try run.press(retry)
                    try await run.settled("the retry to be asked for") {
                        !run.calls("retryOutbox").isEmpty
                    }
                    let sheet = try #require(run.window.attachedSheet)
                    #expect(
                        try AccessibilityTree.layerNodes(in: sheet)
                            .contains {
                                run.names($0).contains("Cancel") && !$0.enabled
                            }
                    )
                    run.app.handle.fakeTransfers.deliverStorageInspector(
                        Self.inspector(waitingFor: nil),
                        of: release.id
                    )
                    try await Self.closeSheetByRead(in: run) {
                        #expect(run.app.line.handOnNext())
                    }
                    #expect(
                        run.app.line.handOnHeld(call: "retryOutbox"),
                        "Closing the sheet ended the retry"
                    )
                }
                let alert = try #require(
                    run.window.attachedSheet,
                    "The failed retry showed no alert"
                )
                let line = try #require(DisplayError(refusal)).line
                #expect(
                    try run.alertWords(in: alert)
                        .contains {
                            $0.contains("Could not retry the upload: \(line)")
                        }
                )
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("The waiting upload's notice names the file that the read names")
    func noticeNamesTheReadsWaitingFile() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try await Self.selectRelease(in: run, table: table)
                // The upload's step names no file, so only the read's own
                // field does.
                run.app.handle.fakeTransfers.deliverStorageInspector(
                    Self.inspector(waitingFor: "Track.flac", step: .queued),
                    of: StorageManagerFixture.local.id
                )
                try await run.settled("the notice to name the file") {
                    try run.lists(
                        "Track.flac is no longer where you imported it from."
                    )
                }
            }
        }
    }

    private static func selectRelease(
        in run: HarnessWindow,
        table: StorageTable
    ) async throws {
        try #require(HostedInput.focus(table, in: run.window))
        try HostedInput.click(row: 0, in: table)
        try await run.settled()
    }

    /// Selects the release, whose upload then waits for a file, and opens its
    /// restore sheet.
    private static func openRestoreSheet(
        in run: HarnessWindow,
        table: StorageTable
    ) async throws {
        try await selectRelease(in: run, table: table)
        run.app.handle.fakeTransfers.deliverStorageInspector(
            inspector(waitingFor: "Track.flac"),
            of: StorageManagerFixture.local.id
        )
        let words = restoreWords
        try await run.settled("the inspector to offer \(words)") {
            try run.element(named: words, as: .button) != nil
        }
        try HostedInput.click(try run.control(words), in: run.window)
        try await run.settled("the restore sheet to open") {
            run.window.attachedSheet != nil
        }
    }

    /// Runs `handOn`, which hands on the read that closes the window's sheet,
    /// waits for the sheet to close and expects AppKit to have ended it
    /// outside a layout pass. The app takes the read on a later turn of the
    /// run loop, and SwiftUI may close the sheet before the test can look, so
    /// this reads the call stack as the sheet ends.
    private static func closeSheetByRead(
        in run: HarnessWindow,
        _ handOn: () -> Void
    ) async throws {
        let ends = CallLog<[String]>()
        let observer = NotificationCenter.default.addObserver(
            forName: NSWindow.didEndSheetNotification,
            object: run.window,
            queue: nil
        ) { _ in ends.record(Thread.callStackSymbols) }
        defer { NotificationCenter.default.removeObserver(observer) }
        handOn()
        try await run.settled("the sheet to close") {
            run.window.attachedSheet == nil
        }
        let stack = try #require(ends.all.first, "AppKit ended no sheet")
        let layout = stack.filter {
            $0.contains(" AppKit ")
                && $0.localizedCaseInsensitiveContains("layout")
        }
        #expect(layout.isEmpty, "a layout pass closed the sheet: \(layout)")
    }

    /// The inspector of the release whose upload waits for `missing`, or of
    /// the release once no upload of it remains. The upload's step is `step`,
    /// or waits for `missing` when the test names none.
    private static func inspector(
        waitingFor missing: String?,
        step: BridgeUploadStep? = nil
    ) -> BridgeStorageInspector {
        let release = StorageManagerFixture.local
        let upload = missing.map { missing in
            BridgeStorageInspectorTransfer.upload(
                release: BridgeInspectedRelease(
                    id: release.id,
                    title: release.album.title,
                    fileCount: UInt64(release.release.fileCount),
                    totalSize: release.release.totalSize
                ),
                upload: BridgeReleaseUpload(
                    summary: [],
                    step: step ?? .waitingForFile(fileName: missing)
                )
            )
        }
        return BridgeStorageInspector(
            transfers: upload.map { [$0] } ?? [],
            waitingFile: missing,
            hasFiles: true,
            files: []
        )
    }
}
