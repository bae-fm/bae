import AppKit
import BaeKit
import FakeCore
import Testing

@testable import StorageManager
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeStorageTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// A failed export in the inspector. Spec §4.6: its notice says *Export
/// failed*, with the error behind *Details* and a *Cancel this export* button.
extension StorageManagerActionTests {
    @Test("Details on a failed export's notice opens its line and causes")
    func failedExportOpensItsErrorBehindDetails() async throws {
        try await StorageManagerFixture.open { run, table in
            try await run.withKeyFocus {
                try await Self.showFailedExport(run, table)
                let shown = try run.texts().map(\.text)
                #expect(shown.contains("Export failed"))
                #expect(shown.contains("Cancel it, then try again."))
                #expect(!run.shownWords().contains(Self.exportCause))
                let details = try run.control("Details")
                let over = try await run.overBudget(
                    .storageManager(.showExportFailureDetails),
                    settling: "the error to show",
                    until: { run.window.attachedSheet != nil }
                ) {
                    try run.click(centerOf: details)
                }
                let alert = try #require(run.window.attachedSheet)
                let words = try run.alertWords(in: alert)
                for said in [
                    "There is no space left. Free up some space.",
                    Self.exportCause,
                ] {
                    #expect(
                        words.contains { $0.contains(said) },
                        "\(said): \(words)"
                    )
                }
                #expect(run.calls("cancelOutput").isEmpty)
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    @Test("Cancel this export on a failed export's notice cancels it")
    func failedExportCancelsFromItsNotice() async throws {
        try await StorageManagerFixture.open(takesKey: false) { run, table in
            try await Self.showFailedExport(run, table)
            // The row's × is named the same; the notice's button is under
            // it.
            let cancel = try #require(
                try run.elements(of: .button)
                    .filter { $0.names.contains("Cancel this export") }
                    .max { run.frame(of: $0).minY < run.frame(of: $1).minY }
            )
            let over = try await run.overBudget(
                .storageManager(.cancelFailedExport),
                settling: "the entry to leave the queue",
                until: {
                    try !run.texts()
                        .contains { $0.text == "Export failed" }
                }
            ) {
                try run.click(centerOf: cancel)
                try await run.settled("the cancel to reach core") {
                    !run.calls("cancelOutput").isEmpty
                }
                run.app.handle.fakeTransfers.storage.deliverInspector(
                    BridgeStorageInspector(
                        releaseId: StorageManagerFixture.local.id,
                        transfers: [],
                        waitingFile: nil,
                        hasFiles: true,
                        files: []
                    ),
                    of: StorageManagerFixture.local.id
                )
            }
            #expect(
                run.calls("cancelOutput") == [
                    StorageManagerFixture.local.id
                ]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    private static let exportCause =
        "No space left on device (os error 28)"
    private static let exportError = BridgeError.Diagnostic(
        category: .diskFull,
        detail: exportCause
    )

    /// Selects the first release and hands its inspector an export of it that
    /// failed.
    private static func showFailedExport(
        _ run: HarnessWindow,
        _ table: StorageTable
    ) async throws {
        let release = StorageManagerFixture.local
        try #require(HostedInput.focus(table, in: run.window))
        try HostedInput.click(row: 0, in: table)
        try await run.settled()
        run.app.handle.fakeTransfers.storage.deliverInspector(
            BridgeStorageInspector(
                releaseId: release.id,
                transfers: [
                    StorageManagerFixture.failedExport(error: exportError)
                ],
                waitingFile: nil,
                hasFiles: true,
                files: []
            ),
            of: release.id
        )
        try await run.settled("the inspector to show the failed export") {
            try run.texts().contains { $0.text == "Export failed" }
        }
    }
}
