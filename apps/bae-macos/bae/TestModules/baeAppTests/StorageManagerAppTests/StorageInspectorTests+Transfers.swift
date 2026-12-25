import BaeKit
import FakeCore
import Testing

@testable import StorageManager
@testable import baeAppHost
@testable import baeAppTestSupport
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
                release: Self.inspectedRelease,
                upload: BridgeReleaseUpload(summary: [], step: .queued)
            ),
            sends: "cancelReleaseTransition",
            counting: .cancelUpload
        )
    }

    @Test("The button on a failed export's row cancels the export")
    func cancelRemovesAFailedExport() async throws {
        let release = StorageManagerFixture.local
        try await Self.press(
            "Cancel this export",
            on: .output(
                operation: BridgeOutputOp(
                    releaseId: release.id,
                    targetDir: "/Music/Exports",
                    fileCount: UInt64(release.release.fileCount),
                    totalSize: release.release.totalSize,
                    release: BridgeQueuedRelease(title: release.album.title),
                    createdAt: 0,
                    state: .failed(error: "refused"),
                    kind: .export
                )
            ),
            sends: "cancelOutput",
            counting: .cancelFailedExport
        )
    }

    @Test("Cancel on a failed pin cancels the download")
    func cancelRemovesAFailedPin() async throws {
        try await Self.press(
            "Cancel",
            on: Self.pin(.failed(error: "Lost")),
            sends: "cancelDownload",
            counting: .cancelFailedPin
        )
    }

    @Test("Cancel upload on a failed move to the cloud cancels the move")
    func cancelUploadEndsAFailedMove() async throws {
        try await Self.press(
            "Cancel upload",
            on: .moveFailed(
                release: Self.inspectedRelease,
                changed: "Track.flac",
                detail: nil
            ),
            sends: "cancelReleaseTransition",
            counting: .cancelFailedMove
        )
    }

    @Test("Retry on a failed pin asks core to download the release again")
    func retryRetriesAFailedPin() async throws {
        try await Self.press(
            "Retry",
            on: Self.pin(.failed(error: "Lost")),
            sends: "retryDownload",
            leaving: [Self.pin(.queued)],
            counting: .retryPin
        )
    }

    private static var inspectedRelease: BridgeInspectedRelease {
        let release = StorageManagerFixture.local
        return BridgeInspectedRelease(
            id: release.id,
            title: release.album.title,
            fileCount: UInt64(release.release.fileCount),
            totalSize: release.release.totalSize
        )
    }

    /// The release's pin in `state`, with its counts while it waits or runs.
    private static func pin(_ state: BridgeDownloadState)
        -> BridgeStorageInspectorTransfer
    {
        let release = StorageManagerFixture.local
        let failed =
            if case .failed = state { true }
            else { false }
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
            summary: failed ? nil : []
        )
    }

    /// Shows the first release's inspector with `transfer`, clicks its button
    /// named `button`, and answers with `leaving` as the transfers that core
    /// then has: the button leaves the window, and core was sent `call` about
    /// the release once. Of two buttons of that name, such as a failed
    /// export's, the upper one is the row's.
    private static func press(
        _ button: String,
        on transfer: BridgeStorageInspectorTransfer,
        sends call: String,
        leaving: [BridgeStorageInspectorTransfer] = [],
        counting interaction: StorageManagerInteraction
    ) async throws {
        let release = StorageManagerFixture.local
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 0, in: table)
                try await run.settled()
                run.app.handle.fakeTransfers.deliverStorageInspector(
                    inspector(transfers: [transfer]),
                    of: release.id
                )
                try await run.settled("the inspector to offer \(button)") {
                    try run.element(named: button, as: .button) != nil
                }
                let pressed = try #require(
                    run.elements(of: .button)
                        .filter { $0.names.contains(button) }
                        .min { run.frame(of: $0).minY < run.frame(of: $1).minY }
                )

                let over = try await run.overBudget(
                    .storageManager(interaction),
                    settling: "\(button) to leave the window",
                    until: {
                        try run.element(named: button, as: .button) == nil
                    }
                ) {
                    try run.click(centerOf: pressed)
                    try await run.settled("core to be sent \(call)") {
                        !run.calls(call).isEmpty
                    }
                    run.app.handle.fakeTransfers.deliverStorageInspector(
                        inspector(transfers: leaving),
                        of: release.id
                    )
                }

                #expect(run.calls(call) == [release.id])
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }
}
