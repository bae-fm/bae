import BaeKit
import FakeCore
import Testing

@testable import StorageManager
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeStorageTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// The buttons of a release's transfers in the inspector. Spec §9.2: a
/// transfer offers cancellation, and a failed pin offers retry and
/// cancellation.
extension StorageInspectorTests {
    @Test("Cancel on a running pin cancels the download")
    func cancelCancelsARunningPin() async throws {
        try await Self.press(
            "Cancel",
            on: Self.pin(.active),
            sends: "cancelDownload",
            counting: .cancelPin
        )
    }

    @Test("Cancel on an upload cancels the release's move")
    func cancelCancelsAnUpload() async throws {
        try await Self.press(
            "Cancel",
            on: .upload(
                release: StorageManagerFixture.inspectedLocal,
                upload: BridgeReleaseUpload(summary: [], step: .queued)
            ),
            sends: "cancelReleaseTransition",
            counting: .cancelUpload
        )
    }

    @Test("The button on a failed export's row cancels the export")
    func cancelRemovesAFailedExport() async throws {
        try await Self.press(
            "Cancel this export",
            on: StorageManagerFixture.failedExport(error: Self.lost),
            sends: "cancelOutput",
            counting: .cancelFailedExport
        )
    }

    @Test("Cancel on a failed pin cancels the download")
    func cancelRemovesAFailedPin() async throws {
        try await Self.press(
            "Cancel",
            on: Self.pin(.failed(error: Self.lost)),
            sends: "cancelDownload",
            counting: .cancelFailedPin
        )
    }

    @Test("Cancel upload on a failed move to the cloud cancels the move")
    func cancelUploadEndsAFailedMove() async throws {
        try await Self.press(
            "Cancel upload",
            on: .moveFailed(
                release: StorageManagerFixture.inspectedLocal,
                failure: BridgeMoveFailure(changed: "Track.flac", detail: nil)
            ),
            sends: "cancelReleaseTransition",
            counting: .cancelFailedMove
        )
    }

    @Test("Retry on a failed pin asks core to download the release again")
    func retryRetriesAFailedPin() async throws {
        try await Self.press(
            "Retry",
            on: Self.pin(.failed(error: Self.lost)),
            sends: "retryDownload",
            leaving: [Self.pin(.queued)],
            counting: .retryPin
        )
    }

    @Test("Retry on a pin that waits for an original asks for it again")
    func retryAsksAgainForAPinThatWaitsForAnOriginal() async throws {
        let original = BridgeAwaitedOriginal(
            fileName: "01 Harbor Lights.flac",
            problem: .missing,
            computer: "Studio Mac"
        )
        try await Self.press(
            "Retry",
            on: Self.pin(.waiting(original: original)),
            showing: [
                "Waiting to pin",
                "01 Harbor Lights.flac is missing on Studio Mac.",
            ],
            sends: "retryDownload",
            leaving: [Self.pin(.queued)],
            counting: .retryPin
        )
    }

    /// The failure of the transfers whose buttons these tests press.
    private static let lost = BridgeError.Diagnostic(
        category: .network,
        detail: "Lost"
    )

    /// The release's pin in `state`, with its counts while it waits its turn
    /// or runs.
    private static func pin(_ state: BridgeDownloadState)
        -> BridgeStorageInspectorTransfer
    {
        let release = StorageManagerFixture.local
        let counted =
            switch state {
            case .queued, .active: true
            case .waiting, .failed: false
            }
        return .download(
            operation: BridgeDownloadOp(
                releaseId: release.id,
                kind: .pin,
                fileCount: UInt64(release.release.fileCount),
                totalSize: release.release.totalSize,
                release: BridgeQueuedRelease(title: release.album.title),
                createdAt: 0,
                state: state
            ),
            summary: counted ? [] : nil
        )
    }

    /// Shows the first release's inspector with `transfer`, clicks its button
    /// named `button`, and answers with `leaving` as the transfers that core
    /// then has: the window says each line of `showing` before the press, the
    /// button leaves the window, and core was sent `call` about
    /// the release once. Of two buttons of that name, such as a failed
    /// export's, the upper one is the row's.
    private static func press(
        _ button: String,
        on transfer: BridgeStorageInspectorTransfer,
        showing lines: [String] = [],
        sends call: String,
        leaving: [BridgeStorageInspectorTransfer] = [],
        counting interaction: StorageManagerInteraction
    ) async throws {
        let release = StorageManagerFixture.local
        try await StorageManagerFixture.open(takesKey: false) { run, table in
            try #require(HostedInput.focus(table, in: run.window))
            try HostedInput.click(row: 0, in: table)
            try await run.settled()
            run.app.handle.fakeTransfers.storage.deliverInspector(
                inspector(transfers: [transfer]),
                of: release.id
            )
            try await run.settled("the inspector to offer \(button)") {
                try run.element(named: button, as: .button) != nil
            }
            let words = try run.layerWords(in: run.window)
            for line in lines {
                #expect(words.contains(line), "\(line): \(words)")
            }
            let pressed = try #require(
                run.elements(of: .button)
                    .filter { $0.names.contains(button) }
                    .min { run.frame(of: $0).minY < run.frame(of: $1).minY }
            )

            let over = try await run.overBudget(
                .storageManager(interaction)
            ) {
                try run.click(centerOf: pressed)
                try await run.settled("core to be sent \(call)") {
                    !run.calls(call).isEmpty
                }
                run.app.handle.fakeTransfers.storage.deliverInspector(
                    inspector(transfers: leaving),
                    of: release.id
                )
            }

            #expect(try run.element(named: button, as: .button) == nil)
            #expect(run.calls(call) == [release.id])
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }
}
