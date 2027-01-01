import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import MacServices
@testable import bae
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeStorageTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// On the Mac that keeps the library, an original that is not where the person
/// imported it from. Spec §6.5: the inspector says which file and what to do,
/// and Reveal in Finder shows where it was.
extension StorageInspectorTests {
    private static let missing = BridgeUnavailableOriginals(
        problem: .missing,
        fileName: "01 Harbor Lights.flac",
        files: 1
    )

    @Test("Reveal in Finder shows where the missing original was")
    func theNoticeOfAMissingOriginalShowsIt() async throws {
        let place = Data("/Music/Glass Harbor".utf8)
        try await Self.revealing(place) { run in
            let words = try run.layerWords(in: run.window)
            for line in [
                "01 Harbor Lights.flac is missing",
                "Put it back in its folder, or connect the drive it is on.",
            ] {
                #expect(words.contains(line), "\(line): \(words)")
            }
            let over = try await run.overBudget(
                .storageManager(.revealOriginal),
                settling: "Finder to be asked",
                until: { !run.panels.revealed.isEmpty }
            ) {
                try run.press("Reveal in Finder")
            }
            #expect(run.panels.revealed == [place])
            #expect(
                run.calls("originalPlace") == [
                    "\(StorageManagerFixture.local.id) 01 Harbor Lights.flac"
                ]
            )
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test("Reveal in Finder for a release that is gone says so")
    func anOriginalOfAReleaseThatLeftSaysSo() async throws {
        // The alert is a sheet, which takes the key focus.
        try await Self.revealing(nil, takesKey: true) { run in
            let over = try await run.overBudget(
                .storageManager(.revealGoneOriginal),
                settling: "the alert to open",
                until: { run.questionPanel != nil }
            ) {
                try run.press("Reveal in Finder")
            }
            #expect(run.panels.revealed.isEmpty)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            try await run.closeAlert(
                saying: "This release is no longer in the library."
            )
        }
    }

    /// Shows the first release's inspector with its original missing, in a
    /// core that answers `place` for where the original is.
    private static func revealing(
        _ place: Data?,
        takesKey: Bool = false,
        _ body: (HarnessWindow) async throws -> Void
    ) async throws {
        try await StorageManagerFixture.open(takesKey: takesKey) { run, table in
            let transfers = run.app.handle.fakeTransfers
            transfers.setOriginalPlace(place)
            try await run.withKeyFocusIfWindowTakesKey {
                try #require(HostedInput.focus(table, in: run.window))
                try HostedInput.click(row: 0, in: table)
                try await run.settled()
                transfers.storage.deliverInspector(
                    inspector(unavailable: missing),
                    of: StorageManagerFixture.local.id
                )
                try await run.settled("the inspector to offer the button") {
                    try run.element(named: "Reveal in Finder", as: .button)
                        != nil
                }
                try await body(run)
            }
        }
    }
}
