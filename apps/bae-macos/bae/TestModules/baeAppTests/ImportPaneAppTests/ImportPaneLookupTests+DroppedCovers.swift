import AppKit
import BaeKit
import FakeCore
import Foundation
import Testing

@testable import MacServices
@testable import ShotsHarness
@testable import baeAppHost
@testable import baeAppTestSupport
@testable import baeImportTestSupport
@testable import baeTestSupport
@testable import baeWorkBudgets

/// *Clear metadata* and the cover that a picture dropped on the folder's cover
/// makes, in each order. Spec §3.6.
extension ImportPaneLookupTests {
    /// Where the person picks *Clear metadata*: the pane's *Metadata* menu,
    /// or the menu of the folder's row.
    enum ClearPlace: CaseIterable {
        case pane, listRow

        var call: String {
            switch self {
            case .pane: PendingWrite.clearMetadata.call
            case .listRow: ImportPaneLookupTests.listActionCall
            }
        }

        fileprivate var budget: ImportPaneInteraction {
            switch self {
            case .pane: .writeClearAfterDroppedCover
            case .listRow: .writeListClearAfterDroppedCover
            }
        }

        /// The work of core's answer to a title, after which a *Clear
        /// metadata* is sent though core refused a cover dropped after it.
        fileprivate var laterRefusalBudget: ImportPaneInteraction {
            switch self {
            case .pane: .writeClearBeforeRefusedCover
            case .listRow: .writeListClearBeforeRefusedCover
            }
        }

        @MainActor
        fileprivate func clear(in run: HarnessWindow) async throws {
            switch self {
            case .pane:
                try await PendingWrite.clearMetadata.press(in: run)
            case .listRow:
                try await ImportPaneLookupTests.confirm(.clearMetadata, in: run)
                try await run.settled("the question to close") {
                    run.window.attachedSheet == nil
                }
            }
            try await run.settled()
        }
    }

    @Test(
        "Clear metadata is sent once core answered the cover dropped before it",
        arguments: ClearPlace.allCases
    )
    func aClearGoesAfterTheDroppedCover(_ place: ClearPlace) async throws {
        let drop = PendingWrite.droppedCover
        try await Self.withPendingWrite(
            drop,
            offering: Self.offeringClear(refusingCovers: false)
        ) { run in
            try await place.clear(in: run)
            #expect(run.calls(place.call).isEmpty)
            let over = try await run.overBudget(
                .importPane(place.budget),
                settling: "Clear metadata to be sent",
                until: { run.calls(place.call).count == 1 }
            ) {
                #expect(run.app.line.handOnHeld(call: drop.call))
            }
            try await run.settled()
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "Clear metadata does nothing when core refuses the cover dropped before it",
        arguments: ClearPlace.allCases
    )
    func aClearBehindARefusedCoverSendsNothing(
        _ place: ClearPlace
    ) async throws {
        let drop = PendingWrite.droppedCover
        let refusal = try #require(
            DisplayError(ImportPaneFixture.titleRefusal)
        )
        try await Self.withPendingWrite(
            drop,
            offering: Self.offeringClear(refusingCovers: true)
        ) { run in
            try await place.clear(in: run)
            let over = try await run.overBudget(
                .importPane(.refuseClearOverDroppedCover),
                settling: "the refusal to show",
                until: { run.window.attachedSheet != nil }
            ) {
                #expect(run.app.line.handOnHeld(call: drop.call))
            }
            try await run.settled()
            #expect(run.calls(place.call).isEmpty)
            try await run.closeAlert(saying: refusal.line)
            #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
        }
    }

    @Test(
        "Clear metadata is sent when core refuses a cover dropped after it",
        arguments: ClearPlace.allCases
    )
    func aCoverRefusedAfterAClearDoesNotStopIt(
        _ place: ClearPlace
    ) async throws {
        let title = "import.setCandidateEditField"
        let drop = PendingWrite.droppedCover
        try await ImportPaneFixture.openInMainWindow(candidate: drop.candidate)
        { fake in
            Self.answerPendingWrites(on: fake, refusing: false)
            Self.offeringClear(refusingCovers: true)(fake)
        } _: { run in
            try await run.withKeyFocus {
                try await ImportPaneFixture.typeAlbumTitle(
                    "Edited Album Title",
                    in: run
                )
                run.app.line.hold(call: title)
                try await place.clear(in: run)
                try await run.settled("the title to be sent") {
                    run.calls(title).count == 1
                }
                try await drop.press(in: run)
                try await run.settled("the refusal to show") {
                    run.window.attachedSheet != nil
                }
                try await run.closeAlert(
                    saying: #require(
                        DisplayError(ImportPaneFixture.titleRefusal)
                    )
                    .line
                )
                #expect(run.calls(place.call).isEmpty)
                let over = try await run.overBudget(
                    .importPane(place.laterRefusalBudget),
                    settling: "Clear metadata to be sent",
                    until: { run.calls(place.call).count == 1 }
                ) {
                    #expect(run.app.line.handOnHeld(call: title))
                }
                try await run.settled()
                #expect(over.isEmpty, "\(over.joined(separator: "\n"))")
            }
        }
    }

    /// Core's answers for a folder whose row offers *Clear metadata*, which
    /// core runs. When `refusingCovers`, core refuses each cover.
    private static func offeringClear(
        refusingCovers: Bool
    ) -> (FakeImport) -> Void {
        { fake in
            if refusingCovers { refuseCovers(on: fake) }
            offer(.clearMetadata, in: fake)
            fake.list.selectionAction.change { $0 = { _, _, _ in [] } }
        }
    }
}
