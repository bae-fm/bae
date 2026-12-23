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
                    try await run.settled("the sheet to close") {
                        run.window.attachedSheet == nil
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

    /// Selects the release, whose upload then waits for a file, and opens its
    /// restore sheet.
    private static func openRestoreSheet(
        in run: HarnessWindow,
        table: StorageTable
    ) async throws {
        try #require(HostedInput.focus(table, in: run.window))
        try HostedInput.click(row: 0, in: table)
        try await run.settled()
        run.app.handle.fakeTransfers.deliverStorageInspector(
            inspector(waitingFor: "Track.flac"),
            of: StorageManagerFixture.local.id
        )
        let words = "Restore source file…"
        try await run.settled("the inspector to offer \(words)") {
            try run.element(named: words, as: .button) != nil
        }
        try HostedInput.click(try run.control(words), in: run.window)
        try await run.settled("the restore sheet to open") {
            run.window.attachedSheet != nil
        }
    }

    /// The inspector of the release whose upload waits for `missing`, or of
    /// the release once no upload of it remains.
    private static func inspector(waitingFor missing: String?)
        -> BridgeStorageInspector
    {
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
                    progress: BridgeUploadProgress(
                        queued: 1,
                        uploading: 0,
                        activity: .queued
                    ),
                    summary: [],
                    step: .waitingForFile(fileName: missing)
                )
            )
        }
        return BridgeStorageInspector(
            transfers: upload.map { [$0] } ?? [],
            hasFiles: true,
            files: []
        )
    }
}
